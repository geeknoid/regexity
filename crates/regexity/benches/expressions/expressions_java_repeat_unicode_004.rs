//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_004";
regexity::regex!(Native0, "\\s@(\\w+)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s@(\\w+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^y]HashSet<L([^;<]*);", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^y]HashSet<L([^;<]*);", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^y]HashMap<L([^;<]*);", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^y]HashMap<L([^;<]*);", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^{]\\{[^{}]*}}", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^{]\\{[^{}]*}}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\slocal\\schanged(.+)which\\sremote\\sdeleted\\s.+",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\slocal\\schanged(.+)which\\sremote\\sdeleted\\s.+",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "The authenticity of host \\'((.*) \\((.*)\\))\\' can\\'t be established\\.\\s?",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "The authenticity of host \\'((.*) \\((.*)\\))\\' can\\'t be established\\.\\s?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, " (\\d+\\.\\d+)", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, " (\\d+\\.\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "appattempt_(\\d+_\\d+)_\\d+", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "appattempt_(\\d+_\\d+)_\\d+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\*2\\^([+-]?\\d+)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\*2\\^([+-]?\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\[ERROR\\] (\\S.+\\.groovy): (-?\\d{1,5}): .+",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\[ERROR\\] (\\S.+\\.groovy): (-?\\d{1,5}): .+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\[ERROR\\] (\\S.+\\.scala): ?(-?\\d{1,5}): .+",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\[ERROR\\] (\\S.+\\.scala): ?(-?\\d{1,5}): .+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\$\\{(project.+?)}", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\$\\{(project.+?)}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "- <(0x[\\da-f]+)> \\(.*\\)", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "- <(0x[\\da-f]+)> \\(.*\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\{([^/]+?)\\}", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\{([^/]+?)\\}", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\$\\{(.+?)}", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\$\\{(.+?)}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\{(.+?)}", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\{(.+?)}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "Running ([A-Z]+) with ([0-9]+) threads .*",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "Running ([A-Z]+) with ([0-9]+) threads .*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "java\\.lang\\.Thread\\.State: (.+)",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "java\\.lang\\.Thread\\.State: (.+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "Carrying virtual thread #(\\d+)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Carrying virtual thread #(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "APPID=(\\w+)", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "APPID=(\\w+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "APPID=(\\w+).*?CONTAINERID=(\\w+)",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "APPID=(\\w+).*?CONTAINERID=(\\w+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "appId=(\\w+).*?name=(\\w+)\\-(\\w+)",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "appId=(\\w+).*?name=(\\w+)\\-(\\w+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "xmlns:(\\w+)=\"(.+?)\"", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "xmlns:(\\w+)=\"(.+?)\"", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "# from (\\S+) by generator (\\S+)\\s*",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "# from (\\S+) by generator (\\S+)\\s*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "<block><id>(\\d+)</id><genstamp>(\\d+)</genstamp><numBytes>(\\d+)</numBytes></block>",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "<block><id>(\\d+)</id><genstamp>(\\d+)</genstamp><numBytes>(\\d+)</numBytes></block>",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\[([^]]+)\\]\\[([^]]+)\\]\\[(\\d+)\\]",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\[([^]]+)\\]\\[([^]]+)\\]\\[(\\d+)\\]",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "Entitlement agent attached in \\[(\\d+)ms\\] \\(attach=\\[(\\d+)ms\\], loadAgent\\+detach=\\[(\\d+)ms\\]\\)",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "Entitlement agent attached in \\[(\\d+)ms\\] \\(attach=\\[(\\d+)ms\\], loadAgent\\+detach=\\[(\\d+)ms\\]\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "java\\.lang\\.Thread\\.State: (.+) \\((.+)\\)",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "java\\.lang\\.Thread\\.State: (.+) \\((.+)\\)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "git@([^:]+):([^\\.]+)\\.git", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "git@([^:]+):([^\\.]+)\\.git", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Updated to revision (\\d+)\\.", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Updated to revision (\\d+)\\.", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "<(\\w+)>", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "<(\\w+)>", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "Exported revision (\\d+)\\.", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "Exported revision (\\d+)\\.", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8337usize,
        id: "83ae60b1a6f6a40d",
        pattern: "\\s@(\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/JavadocBlockTagLocationCheck.java",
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
        index: 6119usize,
        id: "c43ddc30cd109c1f",
        pattern: "[^y]HashSet<L([^;<]*);",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindHEmismatch.java",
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
        index: 6118usize,
        id: "ec8c0ab5e5ec50c9",
        pattern: "[^y]HashMap<L([^;<]*);",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindHEmismatch.java",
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
        index: 6121usize,
        id: "d1d95e4c08b6d921",
        pattern: "[^{]\\{[^{}]*}}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 8356usize,
        id: "4a6d890ba1670996",
        pattern: "\\slocal\\schanged(.+)which\\sremote\\sdeleted\\s.+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/hg4idea/src/org/zmlx/hg4idea/execution/HgDeleteModifyPromptHandler.java",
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
        index: 5194usize,
        id: "745020448da20502",
        pattern: "The authenticity of host \\'((.*) \\((.*)\\))\\' can\\'t be established\\.\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalSshModule.java",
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
        index: 130usize,
        id: "bf0f850632063dc4",
        pattern: " (\\d+\\.\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jpackage/linux/classes/jdk/jpackage/internal/LinuxRpmSystemEnvironmentMixin.java",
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
        index: 13070usize,
        id: "db6714e31f71b80e",
        pattern: "appattempt_(\\d+_\\d+)_\\d+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 6558usize,
        id: "198edd7e74f998ec",
        pattern: "\\*2\\^([+-]?\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/utils/FBUtilities.java",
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
        index: 7381usize,
        id: "86206b05b6caad54",
        pattern: "\\[ERROR\\] (\\S.+\\.groovy): (-?\\d{1,5}): .+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/maven/src/main/java/org/jetbrains/idea/maven/project/MavenGroovyConsoleFilter.java",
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
        index: 7382usize,
        id: "6bee35883e2faed9",
        pattern: "\\[ERROR\\] (\\S.+\\.scala): ?(-?\\d{1,5}): .+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/maven/src/main/java/org/jetbrains/idea/maven/project/MavenScalaConsoleFilter.java",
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
        index: 6316usize,
        id: "e0b184e71d5cf439",
        pattern: "\\$\\{(project.+?)}",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-model-builder/src/main/java/org/apache/maven/model/validation/DefaultModelValidator.java",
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
        index: 3290usize,
        id: "548675d2bec42207",
        pattern: "- <(0x[\\da-f]+)> \\(.*\\)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 8466usize,
        id: "16d98dc146d53569",
        pattern: "\\{([^/]+?)\\}",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/web/util/UriComponents.java",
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
        index: 6304usize,
        id: "52119cafae7e8e3e",
        pattern: "\\$\\{(.+?)}",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-model-builder/src/main/java/org/apache/maven/model/validation/DefaultModelValidator.java",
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
        index: 8452usize,
        id: "68238eeade41bcd6",
        pattern: "\\{(.+?)}",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-messaging/src/main/java/org/springframework/messaging/rsocket/MetadataEncoder.java",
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
        index: 5124usize,
        id: "b1a525d77e1d6249",
        pattern: "Running ([A-Z]+) with ([0-9]+) threads .*",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/StressGraph.java",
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
        index: 13493usize,
        id: "0736242ad18ad074",
        pattern: "java\\.lang\\.Thread\\.State: (.+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 4763usize,
        id: "10df98d33ba42a44",
        pattern: "Carrying virtual thread #(\\d+)",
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
        index: 4592usize,
        id: "db0fb39d0d9c7531",
        pattern: "APPID=(\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 4593usize,
        id: "611ea7b18f79607c",
        pattern: "APPID=(\\w+).*?CONTAINERID=(\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 13069usize,
        id: "220c02964547e223",
        pattern: "appId=(\\w+).*?name=(\\w+)\\-(\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 13924usize,
        id: "8428dc2acd769ffa",
        pattern: "xmlns:(\\w+)=\"(.+?)\"",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/broker/saml/mappers/XPathAttributeMapper.java",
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
        index: 299usize,
        id: "ff59cd3f2dd768dd",
        pattern: "# from (\\S+) by generator (\\S+)\\s*",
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
        index: 4371usize,
        id: "2c60d7d8e53696b5",
        pattern: "<block><id>(\\d+)</id><genstamp>(\\d+)</genstamp><numBytes>(\\d+)</numBytes></block>",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-dynamometer/hadoop-dynamometer-blockgen/src/main/java/org/apache/hadoop/tools/dynamometer/blockgenerator/XMLParser.java",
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
        index: 7360usize,
        id: "c0e9e8b3dd9b1725",
        pattern: "\\[([^]]+)\\]\\[([^]]+)\\]\\[(\\d+)\\]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/search/profile/SearchProfileResults.java",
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
        index: 4822usize,
        id: "dbb4ffb133770e63",
        pattern: "Entitlement agent attached in \\[(\\d+)ms\\] \\(attach=\\[(\\d+)ms\\], loadAgent\\+detach=\\[(\\d+)ms\\]\\)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/entitlement/qa/src/javaRestTest/java/org/elasticsearch/entitlement/qa/EntitlementAgentAttachLoggingIT.java",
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
        index: 13494usize,
        id: "493ac67601e27cbd",
        pattern: "java\\.lang\\.Thread\\.State: (.+) \\((.+)\\)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 13327usize,
        id: "63dfb7b6bc5bab19",
        pattern: "git@([^:]+):([^\\.]+)\\.git",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-conventions/src/main/java/org/elasticsearch/gradle/internal/conventions/info/GitInfo.java",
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
        index: 5220usize,
        id: "041408ffd1ff6718",
        pattern: "Updated to revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 4265usize,
        id: "0f3d226c1e24504a",
        pattern: "<(\\w+)>",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/ViewCFG.java",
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
        index: 4832usize,
        id: "1c66fae30b7519dd",
        pattern: "Exported revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
    fn setup_native_83ae60b1a6f6a40d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_83AE60B1A6F6A40D, GROUP_NAME, "count_java_s_w_83ae60b1a6f6a40d")]
    #[bench::empty(args = (0usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::space_run(args = (8usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::alternating(args = (10usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83ae60b1a6f6a40d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83ae60b1a6f6a40d)]
    fn native_83ae60b1a6f6a40d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83ae60b1a6f6a40d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83ae60b1a6f6a40d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_83AE60B1A6F6A40D, GROUP_NAME, "count_rust_s_w_83ae60b1a6f6a40d")]
    #[bench::empty(args = (0usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83ae60b1a6f6a40d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83ae60b1a6f6a40d)]
    fn rust_83ae60b1a6f6a40d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83ae60b1a6f6a40d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83ae60b1a6f6a40d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83AE60B1A6F6A40D,
        GROUP_NAME,
        "count_rust_s_w_83ae60b1a6f6a40d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83ae60b1a6f6a40d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83ae60b1a6f6a40d)]
    fn reference_83ae60b1a6f6a40d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83ae60b1a6f6a40d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c43ddc30cd109c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C43DDC30CD109C1F,
        GROUP_NAME,
        "count_rust_y_hashset_l_c43ddc30cd109c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c43ddc30cd109c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c43ddc30cd109c1f)]
    fn rust_c43ddc30cd109c1f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c43ddc30cd109c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c43ddc30cd109c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C43DDC30CD109C1F,
        GROUP_NAME,
        "count_rust_y_hashset_l_c43ddc30cd109c1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c43ddc30cd109c1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c43ddc30cd109c1f)]
    fn reference_c43ddc30cd109c1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c43ddc30cd109c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec8c0ab5e5ec50c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC8C0AB5E5EC50C9,
        GROUP_NAME,
        "count_rust_y_hashmap_l_ec8c0ab5e5ec50c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec8c0ab5e5ec50c9)]
    fn rust_ec8c0ab5e5ec50c9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec8c0ab5e5ec50c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec8c0ab5e5ec50c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC8C0AB5E5EC50C9,
        GROUP_NAME,
        "count_rust_y_hashmap_l_ec8c0ab5e5ec50c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec8c0ab5e5ec50c9)]
    fn reference_ec8c0ab5e5ec50c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec8c0ab5e5ec50c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1d95e4c08b6d921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1D95E4C08B6D921,
        GROUP_NAME,
        "count_rust_pattern_d1d95e4c08b6d921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1d95e4c08b6d921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1d95e4c08b6d921)]
    fn rust_d1d95e4c08b6d921(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1d95e4c08b6d921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1d95e4c08b6d921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1D95E4C08B6D921,
        GROUP_NAME,
        "count_rust_pattern_d1d95e4c08b6d921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1d95e4c08b6d921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1d95e4c08b6d921)]
    fn reference_d1d95e4c08b6d921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1d95e4c08b6d921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a6d890ba1670996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A6D890BA1670996,
        GROUP_NAME,
        "count_java_slocal_schanged_which_sremot_4a6d890ba1670996"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a6d890ba1670996)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a6d890ba1670996)]
    fn native_4a6d890ba1670996(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a6d890ba1670996"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a6d890ba1670996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A6D890BA1670996,
        GROUP_NAME,
        "count_rust_slocal_schanged_which_sremot_4a6d890ba1670996"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a6d890ba1670996)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a6d890ba1670996)]
    fn rust_4a6d890ba1670996(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a6d890ba1670996"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a6d890ba1670996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A6D890BA1670996,
        GROUP_NAME,
        "count_rust_slocal_schanged_which_sremot_4a6d890ba1670996"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a6d890ba1670996)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a6d890ba1670996)]
    fn reference_4a6d890ba1670996(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a6d890ba1670996"
        );
        std::hint::black_box(result)
    }
    fn setup_native_745020448da20502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_745020448DA20502,
        GROUP_NAME,
        "count_java_the_authenticity_of_host_745020448da20502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_745020448da20502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_745020448da20502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_745020448da20502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_745020448da20502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_745020448da20502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_745020448da20502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_745020448da20502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_745020448da20502)]
    #[bench::space_run(args = (8usize), setup = setup_native_745020448da20502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_745020448da20502)]
    #[bench::alternating(args = (10usize), setup = setup_native_745020448da20502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_745020448da20502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_745020448da20502)]
    fn native_745020448da20502(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_745020448da20502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_745020448da20502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_745020448DA20502,
        GROUP_NAME,
        "count_rust_the_authenticity_of_host_745020448da20502"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_745020448da20502)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_745020448da20502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_745020448da20502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_745020448da20502)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_745020448da20502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_745020448da20502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_745020448da20502)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_745020448da20502)]
    #[bench::space_run(args = (8usize), setup = setup_rust_745020448da20502)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_745020448da20502)]
    #[bench::alternating(args = (10usize), setup = setup_rust_745020448da20502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_745020448da20502)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_745020448da20502)]
    fn rust_745020448da20502(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_745020448da20502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_745020448da20502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_745020448DA20502,
        GROUP_NAME,
        "count_rust_the_authenticity_of_host_745020448da20502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_745020448da20502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_745020448da20502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_745020448da20502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_745020448da20502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_745020448da20502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_745020448da20502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_745020448da20502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_745020448da20502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_745020448da20502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_745020448da20502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_745020448da20502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_745020448da20502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_745020448da20502)]
    fn reference_745020448da20502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_745020448da20502"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf0f850632063dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BF0F850632063DC4, GROUP_NAME, "count_java_d_d_bf0f850632063dc4")]
    #[bench::empty(args = (0usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf0f850632063dc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf0f850632063dc4)]
    fn native_bf0f850632063dc4(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf0f850632063dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf0f850632063dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF0F850632063DC4, GROUP_NAME, "count_rust_d_d_bf0f850632063dc4")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf0f850632063dc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf0f850632063dc4)]
    fn rust_bf0f850632063dc4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf0f850632063dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf0f850632063dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF0F850632063DC4,
        GROUP_NAME,
        "count_rust_d_d_bf0f850632063dc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf0f850632063dc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf0f850632063dc4)]
    fn reference_bf0f850632063dc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf0f850632063dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db6714e31f71b80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB6714E31F71B80E,
        GROUP_NAME,
        "count_java_appattempt_d_d_d_db6714e31f71b80e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::space_run(args = (8usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::alternating(args = (10usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db6714e31f71b80e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db6714e31f71b80e)]
    fn native_db6714e31f71b80e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db6714e31f71b80e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db6714e31f71b80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB6714E31F71B80E,
        GROUP_NAME,
        "count_rust_appattempt_d_d_d_db6714e31f71b80e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db6714e31f71b80e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db6714e31f71b80e)]
    fn rust_db6714e31f71b80e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db6714e31f71b80e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db6714e31f71b80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB6714E31F71B80E,
        GROUP_NAME,
        "count_rust_appattempt_d_d_d_db6714e31f71b80e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db6714e31f71b80e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db6714e31f71b80e)]
    fn reference_db6714e31f71b80e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db6714e31f71b80e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_198edd7e74f998ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_198EDD7E74F998EC, GROUP_NAME, "count_java_2_d_198edd7e74f998ec")]
    #[bench::empty(args = (0usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_198edd7e74f998ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_198edd7e74f998ec)]
    fn native_198edd7e74f998ec(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_198edd7e74f998ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_198edd7e74f998ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_198EDD7E74F998EC, GROUP_NAME, "count_rust_2_d_198edd7e74f998ec")]
    #[bench::empty(args = (0usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_198edd7e74f998ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_198edd7e74f998ec)]
    fn rust_198edd7e74f998ec(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_198edd7e74f998ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_198edd7e74f998ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_198EDD7E74F998EC,
        GROUP_NAME,
        "count_rust_2_d_198edd7e74f998ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_198edd7e74f998ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_198edd7e74f998ec)]
    fn reference_198edd7e74f998ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_198edd7e74f998ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86206b05b6caad54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86206B05B6CAAD54,
        GROUP_NAME,
        "count_java_error_s_groovy_d_86206b05b6caad54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86206b05b6caad54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86206b05b6caad54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86206b05b6caad54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86206b05b6caad54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86206b05b6caad54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86206b05b6caad54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86206b05b6caad54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86206b05b6caad54)]
    #[bench::space_run(args = (8usize), setup = setup_native_86206b05b6caad54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86206b05b6caad54)]
    #[bench::alternating(args = (10usize), setup = setup_native_86206b05b6caad54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86206b05b6caad54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86206b05b6caad54)]
    fn native_86206b05b6caad54(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86206b05b6caad54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86206b05b6caad54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86206B05B6CAAD54,
        GROUP_NAME,
        "count_rust_error_s_groovy_d_86206b05b6caad54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86206b05b6caad54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86206b05b6caad54)]
    fn rust_86206b05b6caad54(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86206b05b6caad54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86206b05b6caad54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86206B05B6CAAD54,
        GROUP_NAME,
        "count_rust_error_s_groovy_d_86206b05b6caad54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86206b05b6caad54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86206b05b6caad54)]
    fn reference_86206b05b6caad54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86206b05b6caad54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bee35883e2faed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BEE35883E2FAED9,
        GROUP_NAME,
        "count_java_error_s_scala_d_6bee35883e2faed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bee35883e2faed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bee35883e2faed9)]
    fn native_6bee35883e2faed9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bee35883e2faed9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bee35883e2faed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BEE35883E2FAED9,
        GROUP_NAME,
        "count_rust_error_s_scala_d_6bee35883e2faed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bee35883e2faed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bee35883e2faed9)]
    fn rust_6bee35883e2faed9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bee35883e2faed9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bee35883e2faed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BEE35883E2FAED9,
        GROUP_NAME,
        "count_rust_error_s_scala_d_6bee35883e2faed9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bee35883e2faed9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bee35883e2faed9)]
    fn reference_6bee35883e2faed9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bee35883e2faed9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0b184e71d5cf439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0B184E71D5CF439,
        GROUP_NAME,
        "count_java_project_e0b184e71d5cf439"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0b184e71d5cf439)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0b184e71d5cf439)]
    fn native_e0b184e71d5cf439(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0b184e71d5cf439"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0b184e71d5cf439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0B184E71D5CF439,
        GROUP_NAME,
        "count_rust_project_e0b184e71d5cf439"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0b184e71d5cf439)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0b184e71d5cf439)]
    fn rust_e0b184e71d5cf439(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0b184e71d5cf439"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0b184e71d5cf439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0B184E71D5CF439,
        GROUP_NAME,
        "count_rust_project_e0b184e71d5cf439"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0b184e71d5cf439)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0b184e71d5cf439)]
    fn reference_e0b184e71d5cf439(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0b184e71d5cf439"
        );
        std::hint::black_box(result)
    }
    fn setup_native_548675d2bec42207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_548675D2BEC42207,
        GROUP_NAME,
        "count_java_0x_da_f_548675d2bec42207"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_548675d2bec42207)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_548675d2bec42207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_548675d2bec42207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_548675d2bec42207)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_548675d2bec42207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_548675d2bec42207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_548675d2bec42207)]
    #[bench::zero_run(args = (7usize), setup = setup_native_548675d2bec42207)]
    #[bench::space_run(args = (8usize), setup = setup_native_548675d2bec42207)]
    #[bench::newline_run(args = (9usize), setup = setup_native_548675d2bec42207)]
    #[bench::alternating(args = (10usize), setup = setup_native_548675d2bec42207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_548675d2bec42207)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_548675d2bec42207)]
    fn native_548675d2bec42207(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_548675d2bec42207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_548675d2bec42207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_548675D2BEC42207,
        GROUP_NAME,
        "count_rust_0x_da_f_548675d2bec42207"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_548675d2bec42207)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_548675d2bec42207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_548675d2bec42207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_548675d2bec42207)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_548675d2bec42207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_548675d2bec42207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_548675d2bec42207)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_548675d2bec42207)]
    #[bench::space_run(args = (8usize), setup = setup_rust_548675d2bec42207)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_548675d2bec42207)]
    #[bench::alternating(args = (10usize), setup = setup_rust_548675d2bec42207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_548675d2bec42207)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_548675d2bec42207)]
    fn rust_548675d2bec42207(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_548675d2bec42207"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_548675d2bec42207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_548675D2BEC42207,
        GROUP_NAME,
        "count_rust_0x_da_f_548675d2bec42207"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_548675d2bec42207)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_548675d2bec42207)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_548675d2bec42207)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_548675d2bec42207)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_548675d2bec42207)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_548675d2bec42207)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_548675d2bec42207)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_548675d2bec42207)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_548675d2bec42207)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_548675d2bec42207)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_548675d2bec42207)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_548675d2bec42207)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_548675d2bec42207)]
    fn reference_548675d2bec42207(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_548675d2bec42207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16d98dc146d53569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16D98DC146D53569,
        GROUP_NAME,
        "count_rust_pattern_16d98dc146d53569"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16d98dc146d53569)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16d98dc146d53569)]
    fn rust_16d98dc146d53569(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16d98dc146d53569"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16d98dc146d53569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16D98DC146D53569,
        GROUP_NAME,
        "count_rust_pattern_16d98dc146d53569"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16d98dc146d53569)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16d98dc146d53569)]
    fn reference_16d98dc146d53569(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16d98dc146d53569"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52119cafae7e8e3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52119CAFAE7E8E3E,
        GROUP_NAME,
        "count_java_pattern_52119cafae7e8e3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52119cafae7e8e3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52119cafae7e8e3e)]
    fn native_52119cafae7e8e3e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52119cafae7e8e3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52119cafae7e8e3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52119CAFAE7E8E3E,
        GROUP_NAME,
        "count_rust_pattern_52119cafae7e8e3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52119cafae7e8e3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52119cafae7e8e3e)]
    fn rust_52119cafae7e8e3e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52119cafae7e8e3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52119cafae7e8e3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52119CAFAE7E8E3E,
        GROUP_NAME,
        "count_rust_pattern_52119cafae7e8e3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52119cafae7e8e3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52119cafae7e8e3e)]
    fn reference_52119cafae7e8e3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52119cafae7e8e3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68238eeade41bcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68238EEADE41BCD6,
        GROUP_NAME,
        "count_java_pattern_68238eeade41bcd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68238eeade41bcd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68238eeade41bcd6)]
    fn native_68238eeade41bcd6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68238eeade41bcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68238eeade41bcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68238EEADE41BCD6,
        GROUP_NAME,
        "count_rust_pattern_68238eeade41bcd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68238eeade41bcd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68238eeade41bcd6)]
    fn rust_68238eeade41bcd6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68238eeade41bcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68238eeade41bcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68238EEADE41BCD6,
        GROUP_NAME,
        "count_rust_pattern_68238eeade41bcd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68238eeade41bcd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68238eeade41bcd6)]
    fn reference_68238eeade41bcd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68238eeade41bcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1a525d77e1d6249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1A525D77E1D6249,
        GROUP_NAME,
        "count_java_running_a_z_with_b1a525d77e1d6249"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1a525d77e1d6249)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1a525d77e1d6249)]
    fn native_b1a525d77e1d6249(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1a525d77e1d6249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1a525d77e1d6249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1A525D77E1D6249,
        GROUP_NAME,
        "count_rust_running_a_z_with_b1a525d77e1d6249"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1a525d77e1d6249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1a525d77e1d6249)]
    fn rust_b1a525d77e1d6249(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1a525d77e1d6249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1a525d77e1d6249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1A525D77E1D6249,
        GROUP_NAME,
        "count_rust_running_a_z_with_b1a525d77e1d6249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1a525d77e1d6249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1a525d77e1d6249)]
    fn reference_b1a525d77e1d6249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1a525d77e1d6249"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0736242ad18ad074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0736242AD18AD074,
        GROUP_NAME,
        "count_java_java_lang_thread_state_0736242ad18ad074"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0736242ad18ad074)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0736242ad18ad074)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0736242ad18ad074)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0736242ad18ad074)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0736242ad18ad074)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0736242ad18ad074)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0736242ad18ad074)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0736242ad18ad074)]
    #[bench::space_run(args = (8usize), setup = setup_native_0736242ad18ad074)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0736242ad18ad074)]
    #[bench::alternating(args = (10usize), setup = setup_native_0736242ad18ad074)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0736242ad18ad074)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0736242ad18ad074)]
    fn native_0736242ad18ad074(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0736242ad18ad074"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0736242ad18ad074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0736242AD18AD074,
        GROUP_NAME,
        "count_rust_java_lang_thread_state_0736242ad18ad074"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0736242ad18ad074)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0736242ad18ad074)]
    fn rust_0736242ad18ad074(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0736242ad18ad074"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0736242ad18ad074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0736242AD18AD074,
        GROUP_NAME,
        "count_rust_java_lang_thread_state_0736242ad18ad074"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0736242ad18ad074)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0736242ad18ad074)]
    fn reference_0736242ad18ad074(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0736242ad18ad074"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10df98d33ba42a44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10DF98D33BA42A44,
        GROUP_NAME,
        "count_java_carrying_virtual_thread_d_10df98d33ba42a44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::space_run(args = (8usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::alternating(args = (10usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10df98d33ba42a44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10df98d33ba42a44)]
    fn native_10df98d33ba42a44(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10df98d33ba42a44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10df98d33ba42a44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10DF98D33BA42A44,
        GROUP_NAME,
        "count_rust_carrying_virtual_thread_d_10df98d33ba42a44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10df98d33ba42a44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10df98d33ba42a44)]
    fn rust_10df98d33ba42a44(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10df98d33ba42a44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10df98d33ba42a44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10DF98D33BA42A44,
        GROUP_NAME,
        "count_rust_carrying_virtual_thread_d_10df98d33ba42a44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10df98d33ba42a44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10df98d33ba42a44)]
    fn reference_10df98d33ba42a44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10df98d33ba42a44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db0fb39d0d9c7531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB0FB39D0D9C7531,
        GROUP_NAME,
        "count_java_appid_w_db0fb39d0d9c7531"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::space_run(args = (8usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::alternating(args = (10usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db0fb39d0d9c7531)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db0fb39d0d9c7531)]
    fn native_db0fb39d0d9c7531(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db0fb39d0d9c7531"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db0fb39d0d9c7531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB0FB39D0D9C7531,
        GROUP_NAME,
        "count_rust_appid_w_db0fb39d0d9c7531"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db0fb39d0d9c7531)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db0fb39d0d9c7531)]
    fn rust_db0fb39d0d9c7531(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db0fb39d0d9c7531"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db0fb39d0d9c7531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB0FB39D0D9C7531,
        GROUP_NAME,
        "count_rust_appid_w_db0fb39d0d9c7531"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db0fb39d0d9c7531)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db0fb39d0d9c7531)]
    fn reference_db0fb39d0d9c7531(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db0fb39d0d9c7531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_611ea7b18f79607c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_611EA7B18F79607C,
        GROUP_NAME,
        "count_java_appid_w_containerid_w_611ea7b18f79607c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::space_run(args = (8usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::alternating(args = (10usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_611ea7b18f79607c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_611ea7b18f79607c)]
    fn native_611ea7b18f79607c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_611ea7b18f79607c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_611ea7b18f79607c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_611EA7B18F79607C,
        GROUP_NAME,
        "count_rust_appid_w_containerid_w_611ea7b18f79607c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_611ea7b18f79607c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_611ea7b18f79607c)]
    fn rust_611ea7b18f79607c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_611ea7b18f79607c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_611ea7b18f79607c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_611EA7B18F79607C,
        GROUP_NAME,
        "count_rust_appid_w_containerid_w_611ea7b18f79607c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_611ea7b18f79607c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_611ea7b18f79607c)]
    fn reference_611ea7b18f79607c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_611ea7b18f79607c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_220c02964547e223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_220C02964547E223,
        GROUP_NAME,
        "count_java_appid_w_name_w_220c02964547e223"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_220c02964547e223)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_220c02964547e223)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_220c02964547e223)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_220c02964547e223)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_220c02964547e223)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_220c02964547e223)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_220c02964547e223)]
    #[bench::zero_run(args = (7usize), setup = setup_native_220c02964547e223)]
    #[bench::space_run(args = (8usize), setup = setup_native_220c02964547e223)]
    #[bench::newline_run(args = (9usize), setup = setup_native_220c02964547e223)]
    #[bench::alternating(args = (10usize), setup = setup_native_220c02964547e223)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_220c02964547e223)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_220c02964547e223)]
    fn native_220c02964547e223(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_220c02964547e223"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_220c02964547e223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_220C02964547E223,
        GROUP_NAME,
        "count_rust_appid_w_name_w_220c02964547e223"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_220c02964547e223)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_220c02964547e223)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_220c02964547e223)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_220c02964547e223)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_220c02964547e223)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_220c02964547e223)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_220c02964547e223)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_220c02964547e223)]
    #[bench::space_run(args = (8usize), setup = setup_rust_220c02964547e223)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_220c02964547e223)]
    #[bench::alternating(args = (10usize), setup = setup_rust_220c02964547e223)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_220c02964547e223)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_220c02964547e223)]
    fn rust_220c02964547e223(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_220c02964547e223"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_220c02964547e223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_220C02964547E223,
        GROUP_NAME,
        "count_rust_appid_w_name_w_220c02964547e223"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_220c02964547e223)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_220c02964547e223)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_220c02964547e223)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_220c02964547e223)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_220c02964547e223)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_220c02964547e223)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_220c02964547e223)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_220c02964547e223)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_220c02964547e223)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_220c02964547e223)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_220c02964547e223)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_220c02964547e223)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_220c02964547e223)]
    fn reference_220c02964547e223(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_220c02964547e223"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8428dc2acd769ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8428DC2ACD769FFA,
        GROUP_NAME,
        "count_java_xmlns_w_8428dc2acd769ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8428dc2acd769ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8428dc2acd769ffa)]
    fn native_8428dc2acd769ffa(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8428dc2acd769ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8428dc2acd769ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8428DC2ACD769FFA,
        GROUP_NAME,
        "count_rust_xmlns_w_8428dc2acd769ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8428dc2acd769ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8428dc2acd769ffa)]
    fn rust_8428dc2acd769ffa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8428dc2acd769ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8428dc2acd769ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8428DC2ACD769FFA,
        GROUP_NAME,
        "count_rust_xmlns_w_8428dc2acd769ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8428dc2acd769ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8428dc2acd769ffa)]
    fn reference_8428dc2acd769ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8428dc2acd769ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff59cd3f2dd768dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF59CD3F2DD768DD,
        GROUP_NAME,
        "count_java_from_s_by_generator_ff59cd3f2dd768dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff59cd3f2dd768dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff59cd3f2dd768dd)]
    fn native_ff59cd3f2dd768dd(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff59cd3f2dd768dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff59cd3f2dd768dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF59CD3F2DD768DD,
        GROUP_NAME,
        "count_rust_from_s_by_generator_ff59cd3f2dd768dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff59cd3f2dd768dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff59cd3f2dd768dd)]
    fn rust_ff59cd3f2dd768dd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff59cd3f2dd768dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff59cd3f2dd768dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF59CD3F2DD768DD,
        GROUP_NAME,
        "count_rust_from_s_by_generator_ff59cd3f2dd768dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff59cd3f2dd768dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff59cd3f2dd768dd)]
    fn reference_ff59cd3f2dd768dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff59cd3f2dd768dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c60d7d8e53696b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C60D7D8E53696B5,
        GROUP_NAME,
        "count_java_block_id_d_id_2c60d7d8e53696b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c60d7d8e53696b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c60d7d8e53696b5)]
    fn native_2c60d7d8e53696b5(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c60d7d8e53696b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c60d7d8e53696b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C60D7D8E53696B5,
        GROUP_NAME,
        "count_rust_block_id_d_id_2c60d7d8e53696b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c60d7d8e53696b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c60d7d8e53696b5)]
    fn rust_2c60d7d8e53696b5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c60d7d8e53696b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c60d7d8e53696b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C60D7D8E53696B5,
        GROUP_NAME,
        "count_rust_block_id_d_id_2c60d7d8e53696b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c60d7d8e53696b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c60d7d8e53696b5)]
    fn reference_2c60d7d8e53696b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c60d7d8e53696b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0e9e8b3dd9b1725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C0E9E8B3DD9B1725, GROUP_NAME, "count_java_d_c0e9e8b3dd9b1725")]
    #[bench::empty(args = (0usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0e9e8b3dd9b1725)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0e9e8b3dd9b1725)]
    fn native_c0e9e8b3dd9b1725(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0e9e8b3dd9b1725"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0e9e8b3dd9b1725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0E9E8B3DD9B1725, GROUP_NAME, "count_rust_d_c0e9e8b3dd9b1725")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0e9e8b3dd9b1725)]
    fn rust_c0e9e8b3dd9b1725(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0e9e8b3dd9b1725"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0e9e8b3dd9b1725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0E9E8B3DD9B1725,
        GROUP_NAME,
        "count_rust_d_c0e9e8b3dd9b1725"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0e9e8b3dd9b1725)]
    fn reference_c0e9e8b3dd9b1725(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0e9e8b3dd9b1725"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbb4ffb133770e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBB4FFB133770E63,
        GROUP_NAME,
        "count_java_entitlement_agent_attached_i_dbb4ffb133770e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbb4ffb133770e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbb4ffb133770e63)]
    fn native_dbb4ffb133770e63(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbb4ffb133770e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbb4ffb133770e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBB4FFB133770E63,
        GROUP_NAME,
        "count_rust_entitlement_agent_attached_i_dbb4ffb133770e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbb4ffb133770e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbb4ffb133770e63)]
    fn rust_dbb4ffb133770e63(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbb4ffb133770e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbb4ffb133770e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBB4FFB133770E63,
        GROUP_NAME,
        "count_rust_entitlement_agent_attached_i_dbb4ffb133770e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbb4ffb133770e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbb4ffb133770e63)]
    fn reference_dbb4ffb133770e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbb4ffb133770e63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_493ac67601e27cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_493AC67601E27CBD,
        GROUP_NAME,
        "count_java_java_lang_thread_state_493ac67601e27cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_493ac67601e27cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_493ac67601e27cbd)]
    fn native_493ac67601e27cbd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_493ac67601e27cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_493ac67601e27cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_493AC67601E27CBD,
        GROUP_NAME,
        "count_rust_java_lang_thread_state_493ac67601e27cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_493ac67601e27cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_493ac67601e27cbd)]
    fn rust_493ac67601e27cbd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_493ac67601e27cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_493ac67601e27cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_493AC67601E27CBD,
        GROUP_NAME,
        "count_rust_java_lang_thread_state_493ac67601e27cbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_493ac67601e27cbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_493ac67601e27cbd)]
    fn reference_493ac67601e27cbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_493ac67601e27cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63dfb7b6bc5bab19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63DFB7B6BC5BAB19,
        GROUP_NAME,
        "count_rust_git_git_63dfb7b6bc5bab19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63dfb7b6bc5bab19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63dfb7b6bc5bab19)]
    fn rust_63dfb7b6bc5bab19(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63dfb7b6bc5bab19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63dfb7b6bc5bab19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63DFB7B6BC5BAB19,
        GROUP_NAME,
        "count_rust_git_git_63dfb7b6bc5bab19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63dfb7b6bc5bab19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63dfb7b6bc5bab19)]
    fn reference_63dfb7b6bc5bab19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63dfb7b6bc5bab19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_041408ffd1ff6718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_041408FFD1FF6718,
        GROUP_NAME,
        "count_java_updated_to_revision_d_041408ffd1ff6718"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::zero_run(args = (7usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::space_run(args = (8usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::newline_run(args = (9usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::alternating(args = (10usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_041408ffd1ff6718)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_041408ffd1ff6718)]
    fn native_041408ffd1ff6718(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_041408ffd1ff6718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_041408ffd1ff6718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_041408FFD1FF6718,
        GROUP_NAME,
        "count_rust_updated_to_revision_d_041408ffd1ff6718"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_041408ffd1ff6718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_041408ffd1ff6718)]
    fn rust_041408ffd1ff6718(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_041408ffd1ff6718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_041408ffd1ff6718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_041408FFD1FF6718,
        GROUP_NAME,
        "count_rust_updated_to_revision_d_041408ffd1ff6718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_041408ffd1ff6718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_041408ffd1ff6718)]
    fn reference_041408ffd1ff6718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_041408ffd1ff6718"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f3d226c1e24504a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0F3D226C1E24504A, GROUP_NAME, "count_java_w_0f3d226c1e24504a")]
    #[bench::empty(args = (0usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f3d226c1e24504a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f3d226c1e24504a)]
    fn native_0f3d226c1e24504a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f3d226c1e24504a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f3d226c1e24504a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F3D226C1E24504A, GROUP_NAME, "count_rust_w_0f3d226c1e24504a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f3d226c1e24504a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f3d226c1e24504a)]
    fn rust_0f3d226c1e24504a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f3d226c1e24504a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f3d226c1e24504a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F3D226C1E24504A,
        GROUP_NAME,
        "count_rust_w_0f3d226c1e24504a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f3d226c1e24504a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f3d226c1e24504a)]
    fn reference_0f3d226c1e24504a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f3d226c1e24504a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c66fae30b7519dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C66FAE30B7519DD,
        GROUP_NAME,
        "count_java_exported_revision_d_1c66fae30b7519dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c66fae30b7519dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c66fae30b7519dd)]
    fn native_1c66fae30b7519dd(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c66fae30b7519dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c66fae30b7519dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C66FAE30B7519DD,
        GROUP_NAME,
        "count_rust_exported_revision_d_1c66fae30b7519dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c66fae30b7519dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c66fae30b7519dd)]
    fn rust_1c66fae30b7519dd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c66fae30b7519dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c66fae30b7519dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C66FAE30B7519DD,
        GROUP_NAME,
        "count_rust_exported_revision_d_1c66fae30b7519dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c66fae30b7519dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c66fae30b7519dd)]
    fn reference_1c66fae30b7519dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c66fae30b7519dd"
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
                criterion::BenchmarkId::new(NATIVE_83AE60B1A6F6A40D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83ae60b1a6f6a40d(regime);
                    bencher.iter(|| native_83ae60b1a6f6a40d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83AE60B1A6F6A40D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83ae60b1a6f6a40d(regime);
                    bencher.iter(|| rust_83ae60b1a6f6a40d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83AE60B1A6F6A40D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83ae60b1a6f6a40d(regime);
                    bencher.iter(|| reference_83ae60b1a6f6a40d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C43DDC30CD109C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c43ddc30cd109c1f(regime);
                    bencher.iter(|| rust_c43ddc30cd109c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C43DDC30CD109C1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c43ddc30cd109c1f(regime);
                    bencher.iter(|| reference_c43ddc30cd109c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC8C0AB5E5EC50C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec8c0ab5e5ec50c9(regime);
                    bencher.iter(|| rust_ec8c0ab5e5ec50c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC8C0AB5E5EC50C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec8c0ab5e5ec50c9(regime);
                    bencher.iter(|| reference_ec8c0ab5e5ec50c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1D95E4C08B6D921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1d95e4c08b6d921(regime);
                    bencher.iter(|| rust_d1d95e4c08b6d921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1D95E4C08B6D921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1d95e4c08b6d921(regime);
                    bencher.iter(|| reference_d1d95e4c08b6d921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A6D890BA1670996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a6d890ba1670996(regime);
                    bencher.iter(|| native_4a6d890ba1670996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A6D890BA1670996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a6d890ba1670996(regime);
                    bencher.iter(|| rust_4a6d890ba1670996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A6D890BA1670996.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a6d890ba1670996(regime);
                    bencher.iter(|| reference_4a6d890ba1670996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_745020448DA20502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_745020448da20502(regime);
                    bencher.iter(|| native_745020448da20502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_745020448DA20502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_745020448da20502(regime);
                    bencher.iter(|| rust_745020448da20502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_745020448DA20502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_745020448da20502(regime);
                    bencher.iter(|| reference_745020448da20502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF0F850632063DC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf0f850632063dc4(regime);
                    bencher.iter(|| native_bf0f850632063dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF0F850632063DC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf0f850632063dc4(regime);
                    bencher.iter(|| rust_bf0f850632063dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF0F850632063DC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf0f850632063dc4(regime);
                    bencher.iter(|| reference_bf0f850632063dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB6714E31F71B80E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db6714e31f71b80e(regime);
                    bencher.iter(|| native_db6714e31f71b80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB6714E31F71B80E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db6714e31f71b80e(regime);
                    bencher.iter(|| rust_db6714e31f71b80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB6714E31F71B80E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db6714e31f71b80e(regime);
                    bencher.iter(|| reference_db6714e31f71b80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_198EDD7E74F998EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_198edd7e74f998ec(regime);
                    bencher.iter(|| native_198edd7e74f998ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_198EDD7E74F998EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_198edd7e74f998ec(regime);
                    bencher.iter(|| rust_198edd7e74f998ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_198EDD7E74F998EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_198edd7e74f998ec(regime);
                    bencher.iter(|| reference_198edd7e74f998ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86206B05B6CAAD54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86206b05b6caad54(regime);
                    bencher.iter(|| native_86206b05b6caad54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86206B05B6CAAD54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86206b05b6caad54(regime);
                    bencher.iter(|| rust_86206b05b6caad54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86206B05B6CAAD54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86206b05b6caad54(regime);
                    bencher.iter(|| reference_86206b05b6caad54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BEE35883E2FAED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bee35883e2faed9(regime);
                    bencher.iter(|| native_6bee35883e2faed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BEE35883E2FAED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bee35883e2faed9(regime);
                    bencher.iter(|| rust_6bee35883e2faed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BEE35883E2FAED9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bee35883e2faed9(regime);
                    bencher.iter(|| reference_6bee35883e2faed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0B184E71D5CF439.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0b184e71d5cf439(regime);
                    bencher.iter(|| native_e0b184e71d5cf439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0B184E71D5CF439.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0b184e71d5cf439(regime);
                    bencher.iter(|| rust_e0b184e71d5cf439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0B184E71D5CF439.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0b184e71d5cf439(regime);
                    bencher.iter(|| reference_e0b184e71d5cf439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_548675D2BEC42207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_548675d2bec42207(regime);
                    bencher.iter(|| native_548675d2bec42207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_548675D2BEC42207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_548675d2bec42207(regime);
                    bencher.iter(|| rust_548675d2bec42207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_548675D2BEC42207.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_548675d2bec42207(regime);
                    bencher.iter(|| reference_548675d2bec42207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16D98DC146D53569.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16d98dc146d53569(regime);
                    bencher.iter(|| rust_16d98dc146d53569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16D98DC146D53569.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16d98dc146d53569(regime);
                    bencher.iter(|| reference_16d98dc146d53569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52119CAFAE7E8E3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52119cafae7e8e3e(regime);
                    bencher.iter(|| native_52119cafae7e8e3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52119CAFAE7E8E3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52119cafae7e8e3e(regime);
                    bencher.iter(|| rust_52119cafae7e8e3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52119CAFAE7E8E3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52119cafae7e8e3e(regime);
                    bencher.iter(|| reference_52119cafae7e8e3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68238EEADE41BCD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68238eeade41bcd6(regime);
                    bencher.iter(|| native_68238eeade41bcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68238EEADE41BCD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68238eeade41bcd6(regime);
                    bencher.iter(|| rust_68238eeade41bcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68238EEADE41BCD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68238eeade41bcd6(regime);
                    bencher.iter(|| reference_68238eeade41bcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1A525D77E1D6249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1a525d77e1d6249(regime);
                    bencher.iter(|| native_b1a525d77e1d6249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1A525D77E1D6249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1a525d77e1d6249(regime);
                    bencher.iter(|| rust_b1a525d77e1d6249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1A525D77E1D6249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1a525d77e1d6249(regime);
                    bencher.iter(|| reference_b1a525d77e1d6249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0736242AD18AD074.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0736242ad18ad074(regime);
                    bencher.iter(|| native_0736242ad18ad074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0736242AD18AD074.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0736242ad18ad074(regime);
                    bencher.iter(|| rust_0736242ad18ad074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0736242AD18AD074.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0736242ad18ad074(regime);
                    bencher.iter(|| reference_0736242ad18ad074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10DF98D33BA42A44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10df98d33ba42a44(regime);
                    bencher.iter(|| native_10df98d33ba42a44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10DF98D33BA42A44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10df98d33ba42a44(regime);
                    bencher.iter(|| rust_10df98d33ba42a44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10DF98D33BA42A44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10df98d33ba42a44(regime);
                    bencher.iter(|| reference_10df98d33ba42a44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB0FB39D0D9C7531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db0fb39d0d9c7531(regime);
                    bencher.iter(|| native_db0fb39d0d9c7531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB0FB39D0D9C7531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db0fb39d0d9c7531(regime);
                    bencher.iter(|| rust_db0fb39d0d9c7531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB0FB39D0D9C7531.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db0fb39d0d9c7531(regime);
                    bencher.iter(|| reference_db0fb39d0d9c7531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_611EA7B18F79607C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_611ea7b18f79607c(regime);
                    bencher.iter(|| native_611ea7b18f79607c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_611EA7B18F79607C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_611ea7b18f79607c(regime);
                    bencher.iter(|| rust_611ea7b18f79607c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_611EA7B18F79607C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_611ea7b18f79607c(regime);
                    bencher.iter(|| reference_611ea7b18f79607c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_220C02964547E223.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_220c02964547e223(regime);
                    bencher.iter(|| native_220c02964547e223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_220C02964547E223.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_220c02964547e223(regime);
                    bencher.iter(|| rust_220c02964547e223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_220C02964547E223.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_220c02964547e223(regime);
                    bencher.iter(|| reference_220c02964547e223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8428DC2ACD769FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8428dc2acd769ffa(regime);
                    bencher.iter(|| native_8428dc2acd769ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8428DC2ACD769FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8428dc2acd769ffa(regime);
                    bencher.iter(|| rust_8428dc2acd769ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8428DC2ACD769FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8428dc2acd769ffa(regime);
                    bencher.iter(|| reference_8428dc2acd769ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF59CD3F2DD768DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff59cd3f2dd768dd(regime);
                    bencher.iter(|| native_ff59cd3f2dd768dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF59CD3F2DD768DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff59cd3f2dd768dd(regime);
                    bencher.iter(|| rust_ff59cd3f2dd768dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF59CD3F2DD768DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff59cd3f2dd768dd(regime);
                    bencher.iter(|| reference_ff59cd3f2dd768dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C60D7D8E53696B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c60d7d8e53696b5(regime);
                    bencher.iter(|| native_2c60d7d8e53696b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C60D7D8E53696B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c60d7d8e53696b5(regime);
                    bencher.iter(|| rust_2c60d7d8e53696b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C60D7D8E53696B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c60d7d8e53696b5(regime);
                    bencher.iter(|| reference_2c60d7d8e53696b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0E9E8B3DD9B1725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0e9e8b3dd9b1725(regime);
                    bencher.iter(|| native_c0e9e8b3dd9b1725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0E9E8B3DD9B1725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0e9e8b3dd9b1725(regime);
                    bencher.iter(|| rust_c0e9e8b3dd9b1725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0E9E8B3DD9B1725.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0e9e8b3dd9b1725(regime);
                    bencher.iter(|| reference_c0e9e8b3dd9b1725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBB4FFB133770E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbb4ffb133770e63(regime);
                    bencher.iter(|| native_dbb4ffb133770e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBB4FFB133770E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbb4ffb133770e63(regime);
                    bencher.iter(|| rust_dbb4ffb133770e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBB4FFB133770E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbb4ffb133770e63(regime);
                    bencher.iter(|| reference_dbb4ffb133770e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_493AC67601E27CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_493ac67601e27cbd(regime);
                    bencher.iter(|| native_493ac67601e27cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_493AC67601E27CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_493ac67601e27cbd(regime);
                    bencher.iter(|| rust_493ac67601e27cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_493AC67601E27CBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_493ac67601e27cbd(regime);
                    bencher.iter(|| reference_493ac67601e27cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63DFB7B6BC5BAB19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63dfb7b6bc5bab19(regime);
                    bencher.iter(|| rust_63dfb7b6bc5bab19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63DFB7B6BC5BAB19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63dfb7b6bc5bab19(regime);
                    bencher.iter(|| reference_63dfb7b6bc5bab19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_041408FFD1FF6718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_041408ffd1ff6718(regime);
                    bencher.iter(|| native_041408ffd1ff6718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_041408FFD1FF6718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_041408ffd1ff6718(regime);
                    bencher.iter(|| rust_041408ffd1ff6718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_041408FFD1FF6718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_041408ffd1ff6718(regime);
                    bencher.iter(|| reference_041408ffd1ff6718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F3D226C1E24504A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f3d226c1e24504a(regime);
                    bencher.iter(|| native_0f3d226c1e24504a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F3D226C1E24504A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f3d226c1e24504a(regime);
                    bencher.iter(|| rust_0f3d226c1e24504a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F3D226C1E24504A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f3d226c1e24504a(regime);
                    bencher.iter(|| reference_0f3d226c1e24504a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C66FAE30B7519DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c66fae30b7519dd(regime);
                    bencher.iter(|| native_1c66fae30b7519dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C66FAE30B7519DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c66fae30b7519dd(regime);
                    bencher.iter(|| rust_1c66fae30b7519dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C66FAE30B7519DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c66fae30b7519dd(regime);
                    bencher.iter(|| reference_1c66fae30b7519dd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_83AE60B1A6F6A40D , RUST_83AE60B1A6F6A40D , REFERENCE_83AE60B1A6F6A40D , RUST_C43DDC30CD109C1F , REFERENCE_C43DDC30CD109C1F , RUST_EC8C0AB5E5EC50C9 , REFERENCE_EC8C0AB5E5EC50C9 , RUST_D1D95E4C08B6D921 , REFERENCE_D1D95E4C08B6D921 , NATIVE_4A6D890BA1670996 , RUST_4A6D890BA1670996 , REFERENCE_4A6D890BA1670996 , NATIVE_745020448DA20502 , RUST_745020448DA20502 , REFERENCE_745020448DA20502 , NATIVE_BF0F850632063DC4 , RUST_BF0F850632063DC4 , REFERENCE_BF0F850632063DC4 , NATIVE_DB6714E31F71B80E , RUST_DB6714E31F71B80E , REFERENCE_DB6714E31F71B80E , NATIVE_198EDD7E74F998EC , RUST_198EDD7E74F998EC , REFERENCE_198EDD7E74F998EC , NATIVE_86206B05B6CAAD54 , RUST_86206B05B6CAAD54 , REFERENCE_86206B05B6CAAD54 , NATIVE_6BEE35883E2FAED9 , RUST_6BEE35883E2FAED9 , REFERENCE_6BEE35883E2FAED9 , NATIVE_E0B184E71D5CF439 , RUST_E0B184E71D5CF439 , REFERENCE_E0B184E71D5CF439 , NATIVE_548675D2BEC42207 , RUST_548675D2BEC42207 , REFERENCE_548675D2BEC42207 , RUST_16D98DC146D53569 , REFERENCE_16D98DC146D53569 , NATIVE_52119CAFAE7E8E3E , RUST_52119CAFAE7E8E3E , REFERENCE_52119CAFAE7E8E3E , NATIVE_68238EEADE41BCD6 , RUST_68238EEADE41BCD6 , REFERENCE_68238EEADE41BCD6 , NATIVE_B1A525D77E1D6249 , RUST_B1A525D77E1D6249 , REFERENCE_B1A525D77E1D6249 , NATIVE_0736242AD18AD074 , RUST_0736242AD18AD074 , REFERENCE_0736242AD18AD074 , NATIVE_10DF98D33BA42A44 , RUST_10DF98D33BA42A44 , REFERENCE_10DF98D33BA42A44 , NATIVE_DB0FB39D0D9C7531 , RUST_DB0FB39D0D9C7531 , REFERENCE_DB0FB39D0D9C7531 , NATIVE_611EA7B18F79607C , RUST_611EA7B18F79607C , REFERENCE_611EA7B18F79607C , NATIVE_220C02964547E223 , RUST_220C02964547E223 , REFERENCE_220C02964547E223 , NATIVE_8428DC2ACD769FFA , RUST_8428DC2ACD769FFA , REFERENCE_8428DC2ACD769FFA , NATIVE_FF59CD3F2DD768DD , RUST_FF59CD3F2DD768DD , REFERENCE_FF59CD3F2DD768DD , NATIVE_2C60D7D8E53696B5 , RUST_2C60D7D8E53696B5 , REFERENCE_2C60D7D8E53696B5 , NATIVE_C0E9E8B3DD9B1725 , RUST_C0E9E8B3DD9B1725 , REFERENCE_C0E9E8B3DD9B1725 , NATIVE_DBB4FFB133770E63 , RUST_DBB4FFB133770E63 , REFERENCE_DBB4FFB133770E63 , NATIVE_493AC67601E27CBD , RUST_493AC67601E27CBD , REFERENCE_493AC67601E27CBD , RUST_63DFB7B6BC5BAB19 , REFERENCE_63DFB7B6BC5BAB19 , NATIVE_041408FFD1FF6718 , RUST_041408FFD1FF6718 , REFERENCE_041408FFD1FF6718 , NATIVE_0F3D226C1E24504A , RUST_0F3D226C1E24504A , REFERENCE_0F3D226C1E24504A , NATIVE_1C66FAE30B7519DD , RUST_1C66FAE30B7519DD , REFERENCE_1C66FAE30B7519DD] , } , } ,);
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
