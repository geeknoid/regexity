//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_anchored_000";
regexity::regex!(Native0, "(^[A-Z].*):[\\s ]*(.*)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(^[A-Z].*):[\\s ]*(.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(\u{1b}\\[[;\\d]*[ -/]*[@-~])[^\u{1b}]*$",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(\u{1b}\\[[;\\d]*[ -/]*[@-~])[^\u{1b}]*$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([+*&?])(.*?)(->)?$", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([+*&?])(.*?)(->)?$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?s)(?<name>[A-Za-z0-9]+)\\s*(?<label>.*)$",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?s)(?<name>[A-Za-z0-9]+)\\s*(?<label>.*)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?s)(\\s*)(?<name>\\w+)(\\s+)(?<desc>.*)$",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?s)(\\s*)(?<name>\\w+)(\\s+)(?<desc>.*)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(.*)\\s*=>\\s*(.*)\\s*$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(.*)\\s*=>\\s*(.*)\\s*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\d) warning[s]?$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\d) warning[s]?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(([^,]+),.+),([0-9]+)\\|([0-9]+)$",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(([^,]+),.+),([0-9]+)\\|([0-9]+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(([^,]+),.+),([0-9]+)\\|(.+)$", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(([^,]+),.+),([0-9]+)\\|(.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(\\d+\\.\\d+).*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(\\d+\\.\\d+).*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^([+-]?\\d+)([a-zA-Z]{0,2})$", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^([+-]?\\d+)([a-zA-Z]{0,2})$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^([+\\-]?\\d+)([a-zA-Z]{0,2})$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([+\\-]?\\d+)([a-zA-Z]{0,2})$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(Example\\d+)-(config)$", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(Example\\d+)-(config)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(\\?\\s*extends\\s*)(.*)", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(\\?\\s*extends\\s*)(.*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(\\?\\s*super\\s*)(.*)", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(\\?\\s*super\\s*)(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(\\d+)\\s*-\\s*(\\d+)$", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\d+)\\s*-\\s*(\\d+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^([^:/?#]+):([^/].*)", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^([^:/?#]+):([^/].*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(\\d+):(\\d+)$", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(\\d+):(\\d+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(\\w+):(.*)", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\w+):(.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(.*?)(->)?$", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(.*?)(->)?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.*?)%\\{", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.*?)%\\{", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.*)[a-zA-Z]:\\\\(.*)", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.*)[a-zA-Z]:\\\\(.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(.*)[ ]+id:[ ]+([0-9]+)$", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(.*)[ ]+id:[ ]+([0-9]+)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(.*)-(\\d{8}\\.\\d{6})-(\\d+)$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(.*)-(\\d{8}\\.\\d{6})-(\\d+)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?<payload>.*)//(?<markup>\\s*@\\s*\\w+.+?)$",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?<payload>.*)//(?<markup>\\s*@\\s*\\w+.+?)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(\\s*)\\*", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(\\s*)\\*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(.*)://\\[?([0-9a-zA-Z\\-%._:]*)\\]?:(-?[0-9]+)",
    dialect = Java
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(.*)://\\[?([0-9a-zA-Z\\-%._:]*)\\]?:(-?[0-9]+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(AES)([0-9]+)-(.*)$", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(AES)([0-9]+)-(.*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(is).*", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(is).*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(get).*", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(get).*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2899usize,
        id: "ebbdf1014be53a78",
        pattern: "(^[A-Z].*):[\\s ]*(.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/util/ProcfsBasedProcessTree.java",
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
        index: 488usize,
        id: "185fb5f5a4371941",
        pattern: "(\u{1b}\\[[;\\d]*[ -/]*[@-~])[^\u{1b}]*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-embedder/src/main/java/org/apache/maven/cli/MavenCli.java",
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
        index: 2292usize,
        id: "7c4668b854a8715d",
        pattern: "([+*&?])(.*?)(->)?$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectKey.java",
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
        index: 1711usize,
        id: "be0bda6d21547513",
        pattern: "(?s)(?<name>[A-Za-z0-9]+)\\s*(?<label>.*)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/taglet/ToolGuide.java",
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
        index: 1712usize,
        id: "20e78111325bbb89",
        pattern: "(?s)(\\s*)(?<name>\\w+)(\\s+)(?<desc>.*)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/taglet/ExtLink.java",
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
        index: 661usize,
        id: "b5f53268cd7d21d1",
        pattern: "(.*)\\s*=>\\s*(.*)\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/analysis-common/src/main/java/org/elasticsearch/analysis/common/MappingCharFilterFactory.java",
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
        index: 2711usize,
        id: "0fd887b62b046234",
        pattern: "(\\d) warning[s]?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/ant/blob/c5992c16cd55ced71857a1975c9cbbf6fe362c57/src/main/org/apache/tools/ant/taskdefs/Javadoc.java",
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
        index: 8805usize,
        id: "7bc3b043e06688c5",
        pattern: "^(([^,]+),.+),([0-9]+)\\|([0-9]+)$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/tools/edu/umd/cs/findbugs/tools/FilterAndCombineBitfieldPropertyDatabase.java",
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
        index: 8804usize,
        id: "01bf0f4ed8629137",
        pattern: "^(([^,]+),.+),([0-9]+)\\|(.+)$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/tools/edu/umd/cs/findbugs/tools/FilterPropertyDatabase.java",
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
        index: 9989usize,
        id: "85fc57efe837d85a",
        pattern: "^(\\d+\\.\\d+).*",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-vintage-engine/src/main/java/org/junit/vintage/engine/JUnit4VersionCheck.java",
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
        index: 9629usize,
        id: "3715d120219dfd31",
        pattern: "^([+-]?\\d+)([a-zA-Z]{0,2})$",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-context/src/main/java/org/springframework/format/datetime/standard/DurationFormatterUtils.java",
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
        index: 9630usize,
        id: "695a82ff3e6e0c9f",
        pattern: "^([+\\-]?\\d+)([a-zA-Z]{0,2})$",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-core/src/main/java/org/springframework/util/unit/DataSize.java",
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
        index: 9549usize,
        id: "84a05d96d599497d",
        pattern: "^(Example\\d+)-(config)$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/site/SearchIndexGenerator.java",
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
        index: 9908usize,
        id: "c0ff48c13860661b",
        pattern: "^(\\?\\s*extends\\s*)(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-psi-impl/src/com/intellij/psi/impl/compiled/ClsReferenceParameterListImpl.java",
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
        index: 9909usize,
        id: "eccf36b5572de1a9",
        pattern: "^(\\?\\s*super\\s*)(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-psi-impl/src/com/intellij/psi/impl/compiled/ClsReferenceParameterListImpl.java",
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
        index: 9976usize,
        id: "f93077a302963cb8",
        pattern: "^(\\d+)\\s*-\\s*(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-applications/hadoop-yarn-services/hadoop-yarn-services-core/src/main/java/org/apache/hadoop/yarn/service/utils/PortScanner.java",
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
        index: 9779usize,
        id: "7c6105df1e03d49c",
        pattern: "^([^:/?#]+):([^/].*)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/KeycloakUriBuilder.java",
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
        index: 9965usize,
        id: "c33aa73847f02b53",
        pattern: "^(\\d+):(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/SuppressionsStringPrinter.java",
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
        index: 9970usize,
        id: "4340a2af5af787c3",
        pattern: "^(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/api/CmdVersionClient.java",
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
        index: 9971usize,
        id: "3e5c56f7929bed85",
        pattern: "^(\\d+)\\.(\\d+)\\.(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/plugins/PluginsUtils.java",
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
        index: 10075usize,
        id: "fdb91e79090e22e3",
        pattern: "^(\\w+):(.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/filter/AbstractPatternFilter.java",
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
        index: 8877usize,
        id: "06703dc65254da16",
        pattern: "^(.*?)(->)?$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectKey.java",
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
        index: 8876usize,
        id: "e2fe7b4b1c3af56b",
        pattern: "^(.*?)%\\{",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectParser.java",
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
        index: 8862usize,
        id: "3b8a5d1169310787",
        pattern: "^(.*)[a-zA-Z]:\\\\(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/maven/jps/src/org/jetbrains/jps/maven/compiler/MavenEscapeWindowsCharacterUtils.java",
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
        index: 8860usize,
        id: "a04699b1f1da715f",
        pattern: "^(.*)[ ]+id:[ ]+([0-9]+)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/classlist/SortClasslist.java",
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
        index: 8846usize,
        id: "12cb76b90bdcac41",
        pattern: "^(.*)-(\\d{8}\\.\\d{6})-(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-artifact/src/main/java/org/apache/maven/artifact/Artifact.java",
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
        index: 9367usize,
        id: "672dcabdc5a7dfe9",
        pattern: "^(?<payload>.*)//(?<markup>\\s*@\\s*\\w+.+?)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.javadoc/share/classes/jdk/javadoc/internal/doclets/formats/html/taglets/snippet/Parser.java",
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
        index: 10050usize,
        id: "d41043f14d82b195",
        pattern: "^(\\s*)\\*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/JavadocLeadingAsteriskAlignCheck.java",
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
        index: 8856usize,
        id: "b87710ebd612ca90",
        pattern: "^(.*)://\\[?([0-9a-zA-Z\\-%._:]*)\\]?:(-?[0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/server/src/main/java/org/apache/kafka/network/SocketServerConfigs.java",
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
        index: 9525usize,
        id: "5c5d7d209e91053d",
        pattern: "^(AES)([0-9]+)-(.*)$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/CipherSuiteConverter.java",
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
        index: 10208usize,
        id: "580cf3d9ae105f1a",
        pattern: "^(is).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/reflections/Reflections.java",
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
        index: 10148usize,
        id: "6e76acb4a220e83c",
        pattern: "^(get).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/reflections/Reflections.java",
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
    fn setup_native_ebbdf1014be53a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBBDF1014BE53A78,
        GROUP_NAME,
        "count_java_a_z_s_ebbdf1014be53a78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebbdf1014be53a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebbdf1014be53a78)]
    fn native_ebbdf1014be53a78(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebbdf1014be53a78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebbdf1014be53a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBBDF1014BE53A78, GROUP_NAME, "count_rust_a_z_s_ebbdf1014be53a78")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebbdf1014be53a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebbdf1014be53a78)]
    fn rust_ebbdf1014be53a78(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebbdf1014be53a78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebbdf1014be53a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBBDF1014BE53A78,
        GROUP_NAME,
        "count_rust_a_z_s_ebbdf1014be53a78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebbdf1014be53a78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebbdf1014be53a78)]
    fn reference_ebbdf1014be53a78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebbdf1014be53a78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_185fb5f5a4371941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_185FB5F5A4371941, GROUP_NAME, "count_java_d_185fb5f5a4371941")]
    #[bench::empty(args = (0usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::zero_run(args = (7usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::space_run(args = (8usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::newline_run(args = (9usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::alternating(args = (10usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_185fb5f5a4371941)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_185fb5f5a4371941)]
    fn native_185fb5f5a4371941(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_185fb5f5a4371941"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_185fb5f5a4371941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_185FB5F5A4371941, GROUP_NAME, "count_rust_d_185fb5f5a4371941")]
    #[bench::empty(args = (0usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::space_run(args = (8usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::alternating(args = (10usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_185fb5f5a4371941)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_185fb5f5a4371941)]
    fn rust_185fb5f5a4371941(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_185fb5f5a4371941"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_185fb5f5a4371941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_185FB5F5A4371941,
        GROUP_NAME,
        "count_rust_d_185fb5f5a4371941"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_185fb5f5a4371941)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_185fb5f5a4371941)]
    fn reference_185fb5f5a4371941(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_185fb5f5a4371941"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c4668b854a8715d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C4668B854A8715D,
        GROUP_NAME,
        "count_java_pattern_7c4668b854a8715d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c4668b854a8715d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c4668b854a8715d)]
    fn native_7c4668b854a8715d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c4668b854a8715d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c4668b854a8715d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C4668B854A8715D,
        GROUP_NAME,
        "count_rust_pattern_7c4668b854a8715d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c4668b854a8715d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c4668b854a8715d)]
    fn rust_7c4668b854a8715d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c4668b854a8715d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c4668b854a8715d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C4668B854A8715D,
        GROUP_NAME,
        "count_rust_pattern_7c4668b854a8715d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c4668b854a8715d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c4668b854a8715d)]
    fn reference_7c4668b854a8715d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c4668b854a8715d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be0bda6d21547513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE0BDA6D21547513,
        GROUP_NAME,
        "count_java_s_name_a_za_be0bda6d21547513"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be0bda6d21547513)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be0bda6d21547513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be0bda6d21547513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be0bda6d21547513)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be0bda6d21547513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be0bda6d21547513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be0bda6d21547513)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be0bda6d21547513)]
    #[bench::space_run(args = (8usize), setup = setup_native_be0bda6d21547513)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be0bda6d21547513)]
    #[bench::alternating(args = (10usize), setup = setup_native_be0bda6d21547513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be0bda6d21547513)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be0bda6d21547513)]
    fn native_be0bda6d21547513(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be0bda6d21547513"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be0bda6d21547513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE0BDA6D21547513,
        GROUP_NAME,
        "count_rust_s_name_a_za_be0bda6d21547513"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be0bda6d21547513)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be0bda6d21547513)]
    fn rust_be0bda6d21547513(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be0bda6d21547513"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be0bda6d21547513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE0BDA6D21547513,
        GROUP_NAME,
        "count_rust_s_name_a_za_be0bda6d21547513"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be0bda6d21547513)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be0bda6d21547513)]
    fn reference_be0bda6d21547513(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be0bda6d21547513"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20e78111325bbb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20E78111325BBB89,
        GROUP_NAME,
        "count_java_s_s_name_w_20e78111325bbb89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20e78111325bbb89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20e78111325bbb89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20e78111325bbb89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20e78111325bbb89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20e78111325bbb89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20e78111325bbb89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20e78111325bbb89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20e78111325bbb89)]
    #[bench::space_run(args = (8usize), setup = setup_native_20e78111325bbb89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20e78111325bbb89)]
    #[bench::alternating(args = (10usize), setup = setup_native_20e78111325bbb89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20e78111325bbb89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20e78111325bbb89)]
    fn native_20e78111325bbb89(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20e78111325bbb89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20e78111325bbb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20E78111325BBB89,
        GROUP_NAME,
        "count_rust_s_s_name_w_20e78111325bbb89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20e78111325bbb89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20e78111325bbb89)]
    fn rust_20e78111325bbb89(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20e78111325bbb89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20e78111325bbb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20E78111325BBB89,
        GROUP_NAME,
        "count_rust_s_s_name_w_20e78111325bbb89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20e78111325bbb89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20e78111325bbb89)]
    fn reference_20e78111325bbb89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20e78111325bbb89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f53268cd7d21d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F53268CD7D21D1,
        GROUP_NAME,
        "count_java_s_s_s_b5f53268cd7d21d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f53268cd7d21d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f53268cd7d21d1)]
    fn native_b5f53268cd7d21d1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f53268cd7d21d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f53268cd7d21d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5F53268CD7D21D1, GROUP_NAME, "count_rust_s_s_s_b5f53268cd7d21d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f53268cd7d21d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f53268cd7d21d1)]
    fn rust_b5f53268cd7d21d1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f53268cd7d21d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f53268cd7d21d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F53268CD7D21D1,
        GROUP_NAME,
        "count_rust_s_s_s_b5f53268cd7d21d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f53268cd7d21d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f53268cd7d21d1)]
    fn reference_b5f53268cd7d21d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f53268cd7d21d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fd887b62b046234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FD887B62B046234,
        GROUP_NAME,
        "count_java_d_warning_s_0fd887b62b046234"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fd887b62b046234)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fd887b62b046234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fd887b62b046234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fd887b62b046234)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fd887b62b046234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fd887b62b046234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fd887b62b046234)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fd887b62b046234)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fd887b62b046234)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fd887b62b046234)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fd887b62b046234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fd887b62b046234)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fd887b62b046234)]
    fn native_0fd887b62b046234(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fd887b62b046234"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fd887b62b046234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD887B62B046234,
        GROUP_NAME,
        "count_rust_d_warning_s_0fd887b62b046234"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd887b62b046234)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd887b62b046234)]
    fn rust_0fd887b62b046234(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd887b62b046234"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd887b62b046234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD887B62B046234,
        GROUP_NAME,
        "count_rust_d_warning_s_0fd887b62b046234"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd887b62b046234)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd887b62b046234)]
    fn reference_0fd887b62b046234(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd887b62b046234"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bc3b043e06688c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BC3B043E06688C5,
        GROUP_NAME,
        "count_java_0_9_0_9_7bc3b043e06688c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bc3b043e06688c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bc3b043e06688c5)]
    fn native_7bc3b043e06688c5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bc3b043e06688c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bc3b043e06688c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BC3B043E06688C5,
        GROUP_NAME,
        "count_rust_0_9_0_9_7bc3b043e06688c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bc3b043e06688c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bc3b043e06688c5)]
    fn rust_7bc3b043e06688c5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bc3b043e06688c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bc3b043e06688c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BC3B043E06688C5,
        GROUP_NAME,
        "count_rust_0_9_0_9_7bc3b043e06688c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bc3b043e06688c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bc3b043e06688c5)]
    fn reference_7bc3b043e06688c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bc3b043e06688c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01bf0f4ed8629137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_01BF0F4ED8629137, GROUP_NAME, "count_java_0_9_01bf0f4ed8629137")]
    #[bench::empty(args = (0usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::space_run(args = (8usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::alternating(args = (10usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01bf0f4ed8629137)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01bf0f4ed8629137)]
    fn native_01bf0f4ed8629137(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01bf0f4ed8629137"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01bf0f4ed8629137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_01BF0F4ED8629137, GROUP_NAME, "count_rust_0_9_01bf0f4ed8629137")]
    #[bench::empty(args = (0usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01bf0f4ed8629137)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01bf0f4ed8629137)]
    fn rust_01bf0f4ed8629137(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01bf0f4ed8629137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01bf0f4ed8629137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01BF0F4ED8629137,
        GROUP_NAME,
        "count_rust_0_9_01bf0f4ed8629137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01bf0f4ed8629137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01bf0f4ed8629137)]
    fn reference_01bf0f4ed8629137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01bf0f4ed8629137"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85fc57efe837d85a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_85FC57EFE837D85A, GROUP_NAME, "count_java_d_d_85fc57efe837d85a")]
    #[bench::empty(args = (0usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::space_run(args = (8usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::alternating(args = (10usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85fc57efe837d85a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85fc57efe837d85a)]
    fn native_85fc57efe837d85a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85fc57efe837d85a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85fc57efe837d85a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85FC57EFE837D85A, GROUP_NAME, "count_rust_d_d_85fc57efe837d85a")]
    #[bench::empty(args = (0usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85fc57efe837d85a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85fc57efe837d85a)]
    fn rust_85fc57efe837d85a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85fc57efe837d85a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85fc57efe837d85a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85FC57EFE837D85A,
        GROUP_NAME,
        "count_rust_d_d_85fc57efe837d85a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85fc57efe837d85a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85fc57efe837d85a)]
    fn reference_85fc57efe837d85a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85fc57efe837d85a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3715d120219dfd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3715D120219DFD31,
        GROUP_NAME,
        "count_java_d_a_za_z_3715d120219dfd31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3715d120219dfd31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3715d120219dfd31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3715d120219dfd31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3715d120219dfd31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3715d120219dfd31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3715d120219dfd31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3715d120219dfd31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3715d120219dfd31)]
    #[bench::space_run(args = (8usize), setup = setup_native_3715d120219dfd31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3715d120219dfd31)]
    #[bench::alternating(args = (10usize), setup = setup_native_3715d120219dfd31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3715d120219dfd31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3715d120219dfd31)]
    fn native_3715d120219dfd31(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3715d120219dfd31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3715d120219dfd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3715D120219DFD31,
        GROUP_NAME,
        "count_rust_d_a_za_z_3715d120219dfd31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3715d120219dfd31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3715d120219dfd31)]
    fn rust_3715d120219dfd31(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3715d120219dfd31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3715d120219dfd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3715D120219DFD31,
        GROUP_NAME,
        "count_rust_d_a_za_z_3715d120219dfd31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3715d120219dfd31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3715d120219dfd31)]
    fn reference_3715d120219dfd31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3715d120219dfd31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_695a82ff3e6e0c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_695A82FF3E6E0C9F,
        GROUP_NAME,
        "count_java_d_a_za_z_695a82ff3e6e0c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_695a82ff3e6e0c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_695a82ff3e6e0c9f)]
    fn native_695a82ff3e6e0c9f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_695a82ff3e6e0c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_695a82ff3e6e0c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_695A82FF3E6E0C9F,
        GROUP_NAME,
        "count_rust_d_a_za_z_695a82ff3e6e0c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_695a82ff3e6e0c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_695a82ff3e6e0c9f)]
    fn rust_695a82ff3e6e0c9f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_695a82ff3e6e0c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_695a82ff3e6e0c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_695A82FF3E6E0C9F,
        GROUP_NAME,
        "count_rust_d_a_za_z_695a82ff3e6e0c9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_695a82ff3e6e0c9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_695a82ff3e6e0c9f)]
    fn reference_695a82ff3e6e0c9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_695a82ff3e6e0c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84a05d96d599497d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84A05D96D599497D,
        GROUP_NAME,
        "count_java_example_d_config_84a05d96d599497d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84a05d96d599497d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84a05d96d599497d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84a05d96d599497d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84a05d96d599497d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84a05d96d599497d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84a05d96d599497d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84a05d96d599497d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84a05d96d599497d)]
    #[bench::space_run(args = (8usize), setup = setup_native_84a05d96d599497d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84a05d96d599497d)]
    #[bench::alternating(args = (10usize), setup = setup_native_84a05d96d599497d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84a05d96d599497d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84a05d96d599497d)]
    fn native_84a05d96d599497d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84a05d96d599497d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84a05d96d599497d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84A05D96D599497D,
        GROUP_NAME,
        "count_rust_example_d_config_84a05d96d599497d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84a05d96d599497d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84a05d96d599497d)]
    fn rust_84a05d96d599497d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84a05d96d599497d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84a05d96d599497d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84A05D96D599497D,
        GROUP_NAME,
        "count_rust_example_d_config_84a05d96d599497d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84a05d96d599497d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84a05d96d599497d)]
    fn reference_84a05d96d599497d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84a05d96d599497d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0ff48c13860661b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0FF48C13860661B,
        GROUP_NAME,
        "count_java_s_extends_s_c0ff48c13860661b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0ff48c13860661b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0ff48c13860661b)]
    fn native_c0ff48c13860661b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0ff48c13860661b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0ff48c13860661b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0FF48C13860661B,
        GROUP_NAME,
        "count_rust_s_extends_s_c0ff48c13860661b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0ff48c13860661b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0ff48c13860661b)]
    fn rust_c0ff48c13860661b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0ff48c13860661b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0ff48c13860661b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0FF48C13860661B,
        GROUP_NAME,
        "count_rust_s_extends_s_c0ff48c13860661b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0ff48c13860661b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0ff48c13860661b)]
    fn reference_c0ff48c13860661b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0ff48c13860661b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eccf36b5572de1a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECCF36B5572DE1A9,
        GROUP_NAME,
        "count_java_s_super_s_eccf36b5572de1a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eccf36b5572de1a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eccf36b5572de1a9)]
    fn native_eccf36b5572de1a9(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eccf36b5572de1a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eccf36b5572de1a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECCF36B5572DE1A9,
        GROUP_NAME,
        "count_rust_s_super_s_eccf36b5572de1a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eccf36b5572de1a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eccf36b5572de1a9)]
    fn rust_eccf36b5572de1a9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eccf36b5572de1a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eccf36b5572de1a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECCF36B5572DE1A9,
        GROUP_NAME,
        "count_rust_s_super_s_eccf36b5572de1a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eccf36b5572de1a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eccf36b5572de1a9)]
    fn reference_eccf36b5572de1a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eccf36b5572de1a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f93077a302963cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F93077A302963CB8,
        GROUP_NAME,
        "count_java_d_s_s_d_f93077a302963cb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f93077a302963cb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f93077a302963cb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f93077a302963cb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f93077a302963cb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f93077a302963cb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f93077a302963cb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f93077a302963cb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f93077a302963cb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f93077a302963cb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f93077a302963cb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f93077a302963cb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f93077a302963cb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f93077a302963cb8)]
    fn native_f93077a302963cb8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f93077a302963cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f93077a302963cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F93077A302963CB8,
        GROUP_NAME,
        "count_rust_d_s_s_d_f93077a302963cb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f93077a302963cb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f93077a302963cb8)]
    fn rust_f93077a302963cb8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f93077a302963cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f93077a302963cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F93077A302963CB8,
        GROUP_NAME,
        "count_rust_d_s_s_d_f93077a302963cb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f93077a302963cb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f93077a302963cb8)]
    fn reference_f93077a302963cb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f93077a302963cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c6105df1e03d49c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C6105DF1E03D49C,
        GROUP_NAME,
        "count_java_pattern_7c6105df1e03d49c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c6105df1e03d49c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c6105df1e03d49c)]
    fn native_7c6105df1e03d49c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c6105df1e03d49c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c6105df1e03d49c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C6105DF1E03D49C,
        GROUP_NAME,
        "count_rust_pattern_7c6105df1e03d49c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c6105df1e03d49c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c6105df1e03d49c)]
    fn rust_7c6105df1e03d49c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c6105df1e03d49c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c6105df1e03d49c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C6105DF1E03D49C,
        GROUP_NAME,
        "count_rust_pattern_7c6105df1e03d49c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c6105df1e03d49c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c6105df1e03d49c)]
    fn reference_7c6105df1e03d49c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c6105df1e03d49c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c33aa73847f02b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C33AA73847F02B53, GROUP_NAME, "count_java_d_d_c33aa73847f02b53")]
    #[bench::empty(args = (0usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::space_run(args = (8usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::alternating(args = (10usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c33aa73847f02b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c33aa73847f02b53)]
    fn native_c33aa73847f02b53(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c33aa73847f02b53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c33aa73847f02b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C33AA73847F02B53, GROUP_NAME, "count_rust_d_d_c33aa73847f02b53")]
    #[bench::empty(args = (0usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c33aa73847f02b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c33aa73847f02b53)]
    fn rust_c33aa73847f02b53(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c33aa73847f02b53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c33aa73847f02b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C33AA73847F02B53,
        GROUP_NAME,
        "count_rust_d_d_c33aa73847f02b53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c33aa73847f02b53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c33aa73847f02b53)]
    fn reference_c33aa73847f02b53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c33aa73847f02b53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4340a2af5af787c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4340A2AF5AF787C3,
        GROUP_NAME,
        "count_java_d_d_d_4340a2af5af787c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4340a2af5af787c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4340a2af5af787c3)]
    fn native_4340a2af5af787c3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4340a2af5af787c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4340a2af5af787c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4340A2AF5AF787C3, GROUP_NAME, "count_rust_d_d_d_4340a2af5af787c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4340a2af5af787c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4340a2af5af787c3)]
    fn rust_4340a2af5af787c3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4340a2af5af787c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4340a2af5af787c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4340A2AF5AF787C3,
        GROUP_NAME,
        "count_rust_d_d_d_4340a2af5af787c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4340a2af5af787c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4340a2af5af787c3)]
    fn reference_4340a2af5af787c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4340a2af5af787c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e5c56f7929bed85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E5C56F7929BED85,
        GROUP_NAME,
        "count_java_d_d_d_3e5c56f7929bed85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e5c56f7929bed85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e5c56f7929bed85)]
    fn native_3e5c56f7929bed85(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e5c56f7929bed85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e5c56f7929bed85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E5C56F7929BED85, GROUP_NAME, "count_rust_d_d_d_3e5c56f7929bed85")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e5c56f7929bed85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e5c56f7929bed85)]
    fn rust_3e5c56f7929bed85(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e5c56f7929bed85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e5c56f7929bed85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E5C56F7929BED85,
        GROUP_NAME,
        "count_rust_d_d_d_3e5c56f7929bed85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e5c56f7929bed85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e5c56f7929bed85)]
    fn reference_3e5c56f7929bed85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e5c56f7929bed85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdb91e79090e22e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FDB91E79090E22E3, GROUP_NAME, "count_java_w_fdb91e79090e22e3")]
    #[bench::empty(args = (0usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdb91e79090e22e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdb91e79090e22e3)]
    fn native_fdb91e79090e22e3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdb91e79090e22e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdb91e79090e22e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDB91E79090E22E3, GROUP_NAME, "count_rust_w_fdb91e79090e22e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdb91e79090e22e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdb91e79090e22e3)]
    fn rust_fdb91e79090e22e3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdb91e79090e22e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdb91e79090e22e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDB91E79090E22E3,
        GROUP_NAME,
        "count_rust_w_fdb91e79090e22e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdb91e79090e22e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdb91e79090e22e3)]
    fn reference_fdb91e79090e22e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdb91e79090e22e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06703dc65254da16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06703DC65254DA16,
        GROUP_NAME,
        "count_java_pattern_06703dc65254da16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06703dc65254da16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06703dc65254da16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06703dc65254da16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06703dc65254da16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06703dc65254da16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06703dc65254da16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06703dc65254da16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06703dc65254da16)]
    #[bench::space_run(args = (8usize), setup = setup_native_06703dc65254da16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06703dc65254da16)]
    #[bench::alternating(args = (10usize), setup = setup_native_06703dc65254da16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06703dc65254da16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06703dc65254da16)]
    fn native_06703dc65254da16(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06703dc65254da16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06703dc65254da16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06703DC65254DA16,
        GROUP_NAME,
        "count_rust_pattern_06703dc65254da16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06703dc65254da16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06703dc65254da16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06703dc65254da16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06703dc65254da16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06703dc65254da16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06703dc65254da16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06703dc65254da16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06703dc65254da16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06703dc65254da16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06703dc65254da16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06703dc65254da16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06703dc65254da16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06703dc65254da16)]
    fn rust_06703dc65254da16(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06703dc65254da16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06703dc65254da16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06703DC65254DA16,
        GROUP_NAME,
        "count_rust_pattern_06703dc65254da16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06703dc65254da16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06703dc65254da16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06703dc65254da16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06703dc65254da16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06703dc65254da16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06703dc65254da16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06703dc65254da16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06703dc65254da16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06703dc65254da16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06703dc65254da16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06703dc65254da16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06703dc65254da16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06703dc65254da16)]
    fn reference_06703dc65254da16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06703dc65254da16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2fe7b4b1c3af56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2FE7B4B1C3AF56B,
        GROUP_NAME,
        "count_java_pattern_e2fe7b4b1c3af56b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2fe7b4b1c3af56b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2fe7b4b1c3af56b)]
    fn native_e2fe7b4b1c3af56b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2fe7b4b1c3af56b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2fe7b4b1c3af56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2FE7B4B1C3AF56B,
        GROUP_NAME,
        "count_rust_pattern_e2fe7b4b1c3af56b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2fe7b4b1c3af56b)]
    fn rust_e2fe7b4b1c3af56b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2fe7b4b1c3af56b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2fe7b4b1c3af56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2FE7B4B1C3AF56B,
        GROUP_NAME,
        "count_rust_pattern_e2fe7b4b1c3af56b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2fe7b4b1c3af56b)]
    fn reference_e2fe7b4b1c3af56b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2fe7b4b1c3af56b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b8a5d1169310787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B8A5D1169310787,
        GROUP_NAME,
        "count_java_a_za_z_3b8a5d1169310787"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b8a5d1169310787)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b8a5d1169310787)]
    fn native_3b8a5d1169310787(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b8a5d1169310787"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b8a5d1169310787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B8A5D1169310787,
        GROUP_NAME,
        "count_rust_a_za_z_3b8a5d1169310787"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b8a5d1169310787)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b8a5d1169310787)]
    fn rust_3b8a5d1169310787(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b8a5d1169310787"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b8a5d1169310787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B8A5D1169310787,
        GROUP_NAME,
        "count_rust_a_za_z_3b8a5d1169310787"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b8a5d1169310787)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b8a5d1169310787)]
    fn reference_3b8a5d1169310787(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b8a5d1169310787"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a04699b1f1da715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A04699B1F1DA715F,
        GROUP_NAME,
        "count_java_id_0_9_a04699b1f1da715f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a04699b1f1da715f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a04699b1f1da715f)]
    fn native_a04699b1f1da715f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a04699b1f1da715f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a04699b1f1da715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A04699B1F1DA715F,
        GROUP_NAME,
        "count_rust_id_0_9_a04699b1f1da715f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a04699b1f1da715f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a04699b1f1da715f)]
    fn rust_a04699b1f1da715f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a04699b1f1da715f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a04699b1f1da715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A04699B1F1DA715F,
        GROUP_NAME,
        "count_rust_id_0_9_a04699b1f1da715f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a04699b1f1da715f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a04699b1f1da715f)]
    fn reference_a04699b1f1da715f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a04699b1f1da715f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12cb76b90bdcac41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12CB76B90BDCAC41,
        GROUP_NAME,
        "count_java_d_8_d_6_12cb76b90bdcac41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::space_run(args = (8usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::alternating(args = (10usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12cb76b90bdcac41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12cb76b90bdcac41)]
    fn native_12cb76b90bdcac41(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12cb76b90bdcac41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12cb76b90bdcac41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12CB76B90BDCAC41,
        GROUP_NAME,
        "count_rust_d_8_d_6_12cb76b90bdcac41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12cb76b90bdcac41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12cb76b90bdcac41)]
    fn rust_12cb76b90bdcac41(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12cb76b90bdcac41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12cb76b90bdcac41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12CB76B90BDCAC41,
        GROUP_NAME,
        "count_rust_d_8_d_6_12cb76b90bdcac41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12cb76b90bdcac41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12cb76b90bdcac41)]
    fn reference_12cb76b90bdcac41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12cb76b90bdcac41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_672dcabdc5a7dfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_672DCABDC5A7DFE9,
        GROUP_NAME,
        "count_java_payload_markup_s_s_672dcabdc5a7dfe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_672dcabdc5a7dfe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_672dcabdc5a7dfe9)]
    fn native_672dcabdc5a7dfe9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_672dcabdc5a7dfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_672dcabdc5a7dfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_672DCABDC5A7DFE9,
        GROUP_NAME,
        "count_rust_payload_markup_s_s_672dcabdc5a7dfe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_672dcabdc5a7dfe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_672dcabdc5a7dfe9)]
    fn rust_672dcabdc5a7dfe9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_672dcabdc5a7dfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_672dcabdc5a7dfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_672DCABDC5A7DFE9,
        GROUP_NAME,
        "count_rust_payload_markup_s_s_672dcabdc5a7dfe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_672dcabdc5a7dfe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_672dcabdc5a7dfe9)]
    fn reference_672dcabdc5a7dfe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_672dcabdc5a7dfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d41043f14d82b195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D41043F14D82B195, GROUP_NAME, "count_java_s_d41043f14d82b195")]
    #[bench::empty(args = (0usize), setup = setup_native_d41043f14d82b195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d41043f14d82b195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d41043f14d82b195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d41043f14d82b195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d41043f14d82b195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d41043f14d82b195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d41043f14d82b195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d41043f14d82b195)]
    #[bench::space_run(args = (8usize), setup = setup_native_d41043f14d82b195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d41043f14d82b195)]
    #[bench::alternating(args = (10usize), setup = setup_native_d41043f14d82b195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d41043f14d82b195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d41043f14d82b195)]
    fn native_d41043f14d82b195(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d41043f14d82b195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d41043f14d82b195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D41043F14D82B195, GROUP_NAME, "count_rust_s_d41043f14d82b195")]
    #[bench::empty(args = (0usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d41043f14d82b195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d41043f14d82b195)]
    fn rust_d41043f14d82b195(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d41043f14d82b195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d41043f14d82b195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D41043F14D82B195,
        GROUP_NAME,
        "count_rust_s_d41043f14d82b195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d41043f14d82b195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d41043f14d82b195)]
    fn reference_d41043f14d82b195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d41043f14d82b195"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b87710ebd612ca90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B87710EBD612CA90,
        GROUP_NAME,
        "count_java_0_9a_za_z_b87710ebd612ca90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::space_run(args = (8usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::alternating(args = (10usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b87710ebd612ca90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b87710ebd612ca90)]
    fn native_b87710ebd612ca90(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b87710ebd612ca90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b87710ebd612ca90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B87710EBD612CA90,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b87710ebd612ca90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b87710ebd612ca90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b87710ebd612ca90)]
    fn rust_b87710ebd612ca90(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b87710ebd612ca90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b87710ebd612ca90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B87710EBD612CA90,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b87710ebd612ca90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b87710ebd612ca90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b87710ebd612ca90)]
    fn reference_b87710ebd612ca90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b87710ebd612ca90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c5d7d209e91053d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C5D7D209E91053D,
        GROUP_NAME,
        "count_java_aes_0_9_5c5d7d209e91053d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c5d7d209e91053d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c5d7d209e91053d)]
    fn native_5c5d7d209e91053d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c5d7d209e91053d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c5d7d209e91053d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C5D7D209E91053D,
        GROUP_NAME,
        "count_rust_aes_0_9_5c5d7d209e91053d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c5d7d209e91053d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c5d7d209e91053d)]
    fn rust_5c5d7d209e91053d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c5d7d209e91053d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c5d7d209e91053d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C5D7D209E91053D,
        GROUP_NAME,
        "count_rust_aes_0_9_5c5d7d209e91053d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c5d7d209e91053d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c5d7d209e91053d)]
    fn reference_5c5d7d209e91053d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c5d7d209e91053d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580cf3d9ae105f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_580CF3D9AE105F1A, GROUP_NAME, "count_java_is_580cf3d9ae105f1a")]
    #[bench::empty(args = (0usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580cf3d9ae105f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580cf3d9ae105f1a)]
    fn native_580cf3d9ae105f1a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580cf3d9ae105f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_580cf3d9ae105f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_580CF3D9AE105F1A, GROUP_NAME, "count_rust_is_580cf3d9ae105f1a")]
    #[bench::empty(args = (0usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_580cf3d9ae105f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_580cf3d9ae105f1a)]
    fn rust_580cf3d9ae105f1a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_580cf3d9ae105f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_580cf3d9ae105f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_580CF3D9AE105F1A,
        GROUP_NAME,
        "count_rust_is_580cf3d9ae105f1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_580cf3d9ae105f1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_580cf3d9ae105f1a)]
    fn reference_580cf3d9ae105f1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_580cf3d9ae105f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e76acb4a220e83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6E76ACB4A220E83C, GROUP_NAME, "count_java_get_6e76acb4a220e83c")]
    #[bench::empty(args = (0usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e76acb4a220e83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e76acb4a220e83c)]
    fn native_6e76acb4a220e83c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e76acb4a220e83c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e76acb4a220e83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E76ACB4A220E83C, GROUP_NAME, "count_rust_get_6e76acb4a220e83c")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e76acb4a220e83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e76acb4a220e83c)]
    fn rust_6e76acb4a220e83c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e76acb4a220e83c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e76acb4a220e83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E76ACB4A220E83C,
        GROUP_NAME,
        "count_rust_get_6e76acb4a220e83c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e76acb4a220e83c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e76acb4a220e83c)]
    fn reference_6e76acb4a220e83c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e76acb4a220e83c"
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
                criterion::BenchmarkId::new(NATIVE_EBBDF1014BE53A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebbdf1014be53a78(regime);
                    bencher.iter(|| native_ebbdf1014be53a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBBDF1014BE53A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebbdf1014be53a78(regime);
                    bencher.iter(|| rust_ebbdf1014be53a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBBDF1014BE53A78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebbdf1014be53a78(regime);
                    bencher.iter(|| reference_ebbdf1014be53a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_185FB5F5A4371941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_185fb5f5a4371941(regime);
                    bencher.iter(|| native_185fb5f5a4371941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_185FB5F5A4371941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_185fb5f5a4371941(regime);
                    bencher.iter(|| rust_185fb5f5a4371941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_185FB5F5A4371941.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_185fb5f5a4371941(regime);
                    bencher.iter(|| reference_185fb5f5a4371941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C4668B854A8715D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c4668b854a8715d(regime);
                    bencher.iter(|| native_7c4668b854a8715d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C4668B854A8715D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c4668b854a8715d(regime);
                    bencher.iter(|| rust_7c4668b854a8715d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C4668B854A8715D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c4668b854a8715d(regime);
                    bencher.iter(|| reference_7c4668b854a8715d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE0BDA6D21547513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be0bda6d21547513(regime);
                    bencher.iter(|| native_be0bda6d21547513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE0BDA6D21547513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be0bda6d21547513(regime);
                    bencher.iter(|| rust_be0bda6d21547513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE0BDA6D21547513.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be0bda6d21547513(regime);
                    bencher.iter(|| reference_be0bda6d21547513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20E78111325BBB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20e78111325bbb89(regime);
                    bencher.iter(|| native_20e78111325bbb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20E78111325BBB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20e78111325bbb89(regime);
                    bencher.iter(|| rust_20e78111325bbb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20E78111325BBB89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20e78111325bbb89(regime);
                    bencher.iter(|| reference_20e78111325bbb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F53268CD7D21D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f53268cd7d21d1(regime);
                    bencher.iter(|| native_b5f53268cd7d21d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F53268CD7D21D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f53268cd7d21d1(regime);
                    bencher.iter(|| rust_b5f53268cd7d21d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F53268CD7D21D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f53268cd7d21d1(regime);
                    bencher.iter(|| reference_b5f53268cd7d21d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FD887B62B046234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fd887b62b046234(regime);
                    bencher.iter(|| native_0fd887b62b046234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FD887B62B046234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd887b62b046234(regime);
                    bencher.iter(|| rust_0fd887b62b046234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD887B62B046234.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd887b62b046234(regime);
                    bencher.iter(|| reference_0fd887b62b046234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BC3B043E06688C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bc3b043e06688c5(regime);
                    bencher.iter(|| native_7bc3b043e06688c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BC3B043E06688C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bc3b043e06688c5(regime);
                    bencher.iter(|| rust_7bc3b043e06688c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BC3B043E06688C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bc3b043e06688c5(regime);
                    bencher.iter(|| reference_7bc3b043e06688c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01BF0F4ED8629137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01bf0f4ed8629137(regime);
                    bencher.iter(|| native_01bf0f4ed8629137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01BF0F4ED8629137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01bf0f4ed8629137(regime);
                    bencher.iter(|| rust_01bf0f4ed8629137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01BF0F4ED8629137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01bf0f4ed8629137(regime);
                    bencher.iter(|| reference_01bf0f4ed8629137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85FC57EFE837D85A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85fc57efe837d85a(regime);
                    bencher.iter(|| native_85fc57efe837d85a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85FC57EFE837D85A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85fc57efe837d85a(regime);
                    bencher.iter(|| rust_85fc57efe837d85a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85FC57EFE837D85A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85fc57efe837d85a(regime);
                    bencher.iter(|| reference_85fc57efe837d85a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3715D120219DFD31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3715d120219dfd31(regime);
                    bencher.iter(|| native_3715d120219dfd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3715D120219DFD31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3715d120219dfd31(regime);
                    bencher.iter(|| rust_3715d120219dfd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3715D120219DFD31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3715d120219dfd31(regime);
                    bencher.iter(|| reference_3715d120219dfd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_695A82FF3E6E0C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_695a82ff3e6e0c9f(regime);
                    bencher.iter(|| native_695a82ff3e6e0c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_695A82FF3E6E0C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_695a82ff3e6e0c9f(regime);
                    bencher.iter(|| rust_695a82ff3e6e0c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_695A82FF3E6E0C9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_695a82ff3e6e0c9f(regime);
                    bencher.iter(|| reference_695a82ff3e6e0c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84A05D96D599497D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84a05d96d599497d(regime);
                    bencher.iter(|| native_84a05d96d599497d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84A05D96D599497D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84a05d96d599497d(regime);
                    bencher.iter(|| rust_84a05d96d599497d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84A05D96D599497D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84a05d96d599497d(regime);
                    bencher.iter(|| reference_84a05d96d599497d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0FF48C13860661B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0ff48c13860661b(regime);
                    bencher.iter(|| native_c0ff48c13860661b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0FF48C13860661B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0ff48c13860661b(regime);
                    bencher.iter(|| rust_c0ff48c13860661b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0FF48C13860661B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0ff48c13860661b(regime);
                    bencher.iter(|| reference_c0ff48c13860661b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECCF36B5572DE1A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eccf36b5572de1a9(regime);
                    bencher.iter(|| native_eccf36b5572de1a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECCF36B5572DE1A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eccf36b5572de1a9(regime);
                    bencher.iter(|| rust_eccf36b5572de1a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECCF36B5572DE1A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eccf36b5572de1a9(regime);
                    bencher.iter(|| reference_eccf36b5572de1a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F93077A302963CB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f93077a302963cb8(regime);
                    bencher.iter(|| native_f93077a302963cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F93077A302963CB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f93077a302963cb8(regime);
                    bencher.iter(|| rust_f93077a302963cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F93077A302963CB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f93077a302963cb8(regime);
                    bencher.iter(|| reference_f93077a302963cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C6105DF1E03D49C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c6105df1e03d49c(regime);
                    bencher.iter(|| native_7c6105df1e03d49c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C6105DF1E03D49C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c6105df1e03d49c(regime);
                    bencher.iter(|| rust_7c6105df1e03d49c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C6105DF1E03D49C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c6105df1e03d49c(regime);
                    bencher.iter(|| reference_7c6105df1e03d49c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C33AA73847F02B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c33aa73847f02b53(regime);
                    bencher.iter(|| native_c33aa73847f02b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C33AA73847F02B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c33aa73847f02b53(regime);
                    bencher.iter(|| rust_c33aa73847f02b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C33AA73847F02B53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c33aa73847f02b53(regime);
                    bencher.iter(|| reference_c33aa73847f02b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4340A2AF5AF787C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4340a2af5af787c3(regime);
                    bencher.iter(|| native_4340a2af5af787c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4340A2AF5AF787C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4340a2af5af787c3(regime);
                    bencher.iter(|| rust_4340a2af5af787c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4340A2AF5AF787C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4340a2af5af787c3(regime);
                    bencher.iter(|| reference_4340a2af5af787c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E5C56F7929BED85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e5c56f7929bed85(regime);
                    bencher.iter(|| native_3e5c56f7929bed85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E5C56F7929BED85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e5c56f7929bed85(regime);
                    bencher.iter(|| rust_3e5c56f7929bed85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E5C56F7929BED85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e5c56f7929bed85(regime);
                    bencher.iter(|| reference_3e5c56f7929bed85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDB91E79090E22E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdb91e79090e22e3(regime);
                    bencher.iter(|| native_fdb91e79090e22e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDB91E79090E22E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdb91e79090e22e3(regime);
                    bencher.iter(|| rust_fdb91e79090e22e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDB91E79090E22E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdb91e79090e22e3(regime);
                    bencher.iter(|| reference_fdb91e79090e22e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06703DC65254DA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06703dc65254da16(regime);
                    bencher.iter(|| native_06703dc65254da16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06703DC65254DA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06703dc65254da16(regime);
                    bencher.iter(|| rust_06703dc65254da16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06703DC65254DA16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06703dc65254da16(regime);
                    bencher.iter(|| reference_06703dc65254da16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2FE7B4B1C3AF56B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2fe7b4b1c3af56b(regime);
                    bencher.iter(|| native_e2fe7b4b1c3af56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2FE7B4B1C3AF56B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2fe7b4b1c3af56b(regime);
                    bencher.iter(|| rust_e2fe7b4b1c3af56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2FE7B4B1C3AF56B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2fe7b4b1c3af56b(regime);
                    bencher.iter(|| reference_e2fe7b4b1c3af56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B8A5D1169310787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b8a5d1169310787(regime);
                    bencher.iter(|| native_3b8a5d1169310787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B8A5D1169310787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b8a5d1169310787(regime);
                    bencher.iter(|| rust_3b8a5d1169310787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B8A5D1169310787.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b8a5d1169310787(regime);
                    bencher.iter(|| reference_3b8a5d1169310787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A04699B1F1DA715F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a04699b1f1da715f(regime);
                    bencher.iter(|| native_a04699b1f1da715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A04699B1F1DA715F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a04699b1f1da715f(regime);
                    bencher.iter(|| rust_a04699b1f1da715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A04699B1F1DA715F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a04699b1f1da715f(regime);
                    bencher.iter(|| reference_a04699b1f1da715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12CB76B90BDCAC41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12cb76b90bdcac41(regime);
                    bencher.iter(|| native_12cb76b90bdcac41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12CB76B90BDCAC41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12cb76b90bdcac41(regime);
                    bencher.iter(|| rust_12cb76b90bdcac41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12CB76B90BDCAC41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12cb76b90bdcac41(regime);
                    bencher.iter(|| reference_12cb76b90bdcac41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_672DCABDC5A7DFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_672dcabdc5a7dfe9(regime);
                    bencher.iter(|| native_672dcabdc5a7dfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_672DCABDC5A7DFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_672dcabdc5a7dfe9(regime);
                    bencher.iter(|| rust_672dcabdc5a7dfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_672DCABDC5A7DFE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_672dcabdc5a7dfe9(regime);
                    bencher.iter(|| reference_672dcabdc5a7dfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D41043F14D82B195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d41043f14d82b195(regime);
                    bencher.iter(|| native_d41043f14d82b195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D41043F14D82B195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d41043f14d82b195(regime);
                    bencher.iter(|| rust_d41043f14d82b195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D41043F14D82B195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d41043f14d82b195(regime);
                    bencher.iter(|| reference_d41043f14d82b195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B87710EBD612CA90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b87710ebd612ca90(regime);
                    bencher.iter(|| native_b87710ebd612ca90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B87710EBD612CA90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b87710ebd612ca90(regime);
                    bencher.iter(|| rust_b87710ebd612ca90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B87710EBD612CA90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b87710ebd612ca90(regime);
                    bencher.iter(|| reference_b87710ebd612ca90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C5D7D209E91053D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c5d7d209e91053d(regime);
                    bencher.iter(|| native_5c5d7d209e91053d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C5D7D209E91053D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c5d7d209e91053d(regime);
                    bencher.iter(|| rust_5c5d7d209e91053d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C5D7D209E91053D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c5d7d209e91053d(regime);
                    bencher.iter(|| reference_5c5d7d209e91053d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580CF3D9AE105F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580cf3d9ae105f1a(regime);
                    bencher.iter(|| native_580cf3d9ae105f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_580CF3D9AE105F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_580cf3d9ae105f1a(regime);
                    bencher.iter(|| rust_580cf3d9ae105f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_580CF3D9AE105F1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_580cf3d9ae105f1a(regime);
                    bencher.iter(|| reference_580cf3d9ae105f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E76ACB4A220E83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e76acb4a220e83c(regime);
                    bencher.iter(|| native_6e76acb4a220e83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E76ACB4A220E83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e76acb4a220e83c(regime);
                    bencher.iter(|| rust_6e76acb4a220e83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E76ACB4A220E83C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e76acb4a220e83c(regime);
                    bencher.iter(|| reference_6e76acb4a220e83c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EBBDF1014BE53A78 , RUST_EBBDF1014BE53A78 , REFERENCE_EBBDF1014BE53A78 , NATIVE_185FB5F5A4371941 , RUST_185FB5F5A4371941 , REFERENCE_185FB5F5A4371941 , NATIVE_7C4668B854A8715D , RUST_7C4668B854A8715D , REFERENCE_7C4668B854A8715D , NATIVE_BE0BDA6D21547513 , RUST_BE0BDA6D21547513 , REFERENCE_BE0BDA6D21547513 , NATIVE_20E78111325BBB89 , RUST_20E78111325BBB89 , REFERENCE_20E78111325BBB89 , NATIVE_B5F53268CD7D21D1 , RUST_B5F53268CD7D21D1 , REFERENCE_B5F53268CD7D21D1 , NATIVE_0FD887B62B046234 , RUST_0FD887B62B046234 , REFERENCE_0FD887B62B046234 , NATIVE_7BC3B043E06688C5 , RUST_7BC3B043E06688C5 , REFERENCE_7BC3B043E06688C5 , NATIVE_01BF0F4ED8629137 , RUST_01BF0F4ED8629137 , REFERENCE_01BF0F4ED8629137 , NATIVE_85FC57EFE837D85A , RUST_85FC57EFE837D85A , REFERENCE_85FC57EFE837D85A , NATIVE_3715D120219DFD31 , RUST_3715D120219DFD31 , REFERENCE_3715D120219DFD31 , NATIVE_695A82FF3E6E0C9F , RUST_695A82FF3E6E0C9F , REFERENCE_695A82FF3E6E0C9F , NATIVE_84A05D96D599497D , RUST_84A05D96D599497D , REFERENCE_84A05D96D599497D , NATIVE_C0FF48C13860661B , RUST_C0FF48C13860661B , REFERENCE_C0FF48C13860661B , NATIVE_ECCF36B5572DE1A9 , RUST_ECCF36B5572DE1A9 , REFERENCE_ECCF36B5572DE1A9 , NATIVE_F93077A302963CB8 , RUST_F93077A302963CB8 , REFERENCE_F93077A302963CB8 , NATIVE_7C6105DF1E03D49C , RUST_7C6105DF1E03D49C , REFERENCE_7C6105DF1E03D49C , NATIVE_C33AA73847F02B53 , RUST_C33AA73847F02B53 , REFERENCE_C33AA73847F02B53 , NATIVE_4340A2AF5AF787C3 , RUST_4340A2AF5AF787C3 , REFERENCE_4340A2AF5AF787C3 , NATIVE_3E5C56F7929BED85 , RUST_3E5C56F7929BED85 , REFERENCE_3E5C56F7929BED85 , NATIVE_FDB91E79090E22E3 , RUST_FDB91E79090E22E3 , REFERENCE_FDB91E79090E22E3 , NATIVE_06703DC65254DA16 , RUST_06703DC65254DA16 , REFERENCE_06703DC65254DA16 , NATIVE_E2FE7B4B1C3AF56B , RUST_E2FE7B4B1C3AF56B , REFERENCE_E2FE7B4B1C3AF56B , NATIVE_3B8A5D1169310787 , RUST_3B8A5D1169310787 , REFERENCE_3B8A5D1169310787 , NATIVE_A04699B1F1DA715F , RUST_A04699B1F1DA715F , REFERENCE_A04699B1F1DA715F , NATIVE_12CB76B90BDCAC41 , RUST_12CB76B90BDCAC41 , REFERENCE_12CB76B90BDCAC41 , NATIVE_672DCABDC5A7DFE9 , RUST_672DCABDC5A7DFE9 , REFERENCE_672DCABDC5A7DFE9 , NATIVE_D41043F14D82B195 , RUST_D41043F14D82B195 , REFERENCE_D41043F14D82B195 , NATIVE_B87710EBD612CA90 , RUST_B87710EBD612CA90 , REFERENCE_B87710EBD612CA90 , NATIVE_5C5D7D209E91053D , RUST_5C5D7D209E91053D , REFERENCE_5C5D7D209E91053D , NATIVE_580CF3D9AE105F1A , RUST_580CF3D9AE105F1A , REFERENCE_580CF3D9AE105F1A , NATIVE_6E76ACB4A220E83C , RUST_6E76ACB4A220E83C , REFERENCE_6E76ACB4A220E83C] , } , } ,);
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
