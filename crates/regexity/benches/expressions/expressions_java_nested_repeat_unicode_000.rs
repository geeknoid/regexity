//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_unicode_000";
regexity::regex!(
    Native0,
    "([\\p{L}0-9\\.\\-\\_\\+]+@([\\p{L}0-9\\-\\_]+(\\.)?)+(com|net|[a-z]{2})?)",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "([\\p{L}0-9\\.\\-\\_\\+]+@([\\p{L}0-9\\-\\_]+(\\.)?)+(com|net|[a-z]{2})?)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(-[DJPX]\\w+(\\.\\w+)*.*|-[DJPX])", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(-[DJPX]\\w+(\\.\\w+)*.*|-[DJPX])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "((DEFAULT)|((RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?/?(L|U)?)))",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "((DEFAULT)|((RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?/?(L|U)?)))",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([1-9]\\d*) ?((?:[nμm]?s)|m|h|d)?", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([1-9]\\d*) ?((?:[nμm]?s)|m|h|d)?", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(.+?)(?:\\.(\\w+))?\\.\\w+", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(.+?)(?:\\.(\\w+))?\\.\\w+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([^&=]+)(=?)([^&]+)?", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([^&=]+)(=?)([^&]+)?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([^/@]+)(/([^/@]+))?(@([^/@]+))?", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([^/@]+)(/([^/@]+))?(@([^/@]+))?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\d+)(\\.\\d+\\.\\d+(?:\\.\\d+)?)?\\+(\\d+(?:\\.\\d+)?)(@([a-f0-9]{32}))?",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(\\d+)(\\.\\d+\\.\\d+(?:\\.\\d+)?)?\\+(\\d+(?:\\.\\d+)?)(@([a-f0-9]{32}))?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "([\\w*]+)(?:\\s+([\\w*]+))?\\s*\\{([^}]+)\\}",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "([\\w*]+)(?:\\s+([\\w*]+))?\\s*\\{([^}]+)\\}",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(\\d+)(?:[^\\d]+(\\d+))?(?:[^\\d]+(\\d+))?.*",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(\\d+)(?:[^\\d]+(\\d+))?(?:[^\\d]+(\\d+))?.*",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "([^-]+)(?:-((:?alpha|beta|rc)[0-9]+))?(?:-SNAPSHOT)?",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "([^-]+)(?:-((:?alpha|beta|rc)[0-9]+))?(?:-SNAPSHOT)?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?<parentIdentifier>.+)\\[(?<indices>(\\d+)(\\.\\.\\d+)?(\\s*,\\s*(\\d+)(\\.\\.\\d+)?)*)]",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?<parentIdentifier>.+)\\[(?<indices>(\\d+)(\\.\\.\\d+)?(\\s*,\\s*(\\d+)(\\.\\.\\d+)?)*)]",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(\\d+):(\\d+)(:(\\d+))?", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(\\d+):(\\d+)(:(\\d+))?", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(\\d+)\\.(\\d+)\\.(\\d+)(?:-(alpha\\d+|beta\\d+|rc\\d+|SNAPSHOT))?",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(\\d+)\\.(\\d+)\\.(\\d+)(?:-(alpha\\d+|beta\\d+|rc\\d+|SNAPSHOT))?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(\\d+)-(?:ea|rc)\\+(\\d+)(@([a-f0-9]{32}))?",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(\\d+)-(?:ea|rc)\\+(\\d+)(@([a-f0-9]{32}))?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "([A-Z]{3})\\s*,\\s*(\\d{3})\\s*,\\s*(\\d+)\\s*,?\\s*(\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2})?",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "([A-Z]{3})\\s*,\\s*(\\d{3})\\s*,\\s*(\\d+)\\s*,?\\s*(\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2})?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "([^$]*)(\\$(\\d*))?", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "([^$]*)(\\$(\\d*))?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "([^/@]*)(/([^/@]*))?@([^/@]*)", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "([^/@]*)(/([^/@]*))?@([^/@]*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "([^:,]*)(?::(?:([0-9]*)|(?:([0-9]*)-([0-9]*))))?",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "([^:,]*)(?::(?:([0-9]*)|(?:([0-9]*)-([0-9]*))))?",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(.*):\\[(\\*|\\d+(,\\d+)*)]", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(.*):\\[(\\*|\\d+(,\\d+)*)]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(\\d)(u\\d+)\\+(b\\d+?)(@([a-f0-9]{32}))?",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(\\d)(u\\d+)\\+(b\\d+?)(@([a-f0-9]{32}))?",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(0|[1-9]\\d*)(\\.(0|[1-9]\\d*))*", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(0|[1-9]\\d*)(\\.(0|[1-9]\\d*))*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(http://|https://)[\\w-]+(\\.[\\w-]+)*(:[\\d]{2,5})?",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(http://|https://)[\\w-]+(\\.[\\w-]+)*(:[\\d]{2,5})?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?U)(\\p{L}\\p{M}*)+('?(\\p{L}\\p{M}*)+)?",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?U)(\\p{L}\\p{M}*)+('?(\\p{L}\\p{M}*)+)?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(\\d+\\.\\d+\\s+){3}\\d+/\\d+\\s+\\d+",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(\\d+\\.\\d+\\s+){3}\\d+/\\d+\\s+\\d+",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}(:\\d+)?",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}(:\\d+)?",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\s*(\\d+)\\s*:?\\s*(\\w+)\\s*(.*)(?://(.*))?",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\s*(\\d+)\\s*:?\\s*(\\w+)\\s*(.*)(?://(.*))?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\s*([\\S&&[^:,]]*)(:([\\S&&[^,]]*))?\\s*(,(.*))?",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\s*([\\S&&[^:,]]*)(:([\\S&&[^,]]*))?\\s*(,(.*))?",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\s*((DEFAULT)|(RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?))/?(L)?",
    dialect = Java
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\s*((DEFAULT)|(RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?))/?(L)?",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    ".* +(?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?):(?<scope>[^ ]*)(?<optional> \\(optional\\))?",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    ".* +(?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?):(?<scope>[^ ]*)(?<optional> \\(optional\\))?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*(\\S+\\s+)*?", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*(\\S+\\s+)*?", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    ".* (?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?) in the shaded jar",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    ".* (?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?) in the shaded jar",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2421usize,
        id: "760a7e595313b659",
        pattern: "([\\p{L}0-9\\.\\-\\_\\+]+@([\\p{L}0-9\\-\\_]+(\\.)?)+(com|net|[a-z]{2})?)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/PlainTextSplitter.java",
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
        index: 625usize,
        id: "d758fbc93c964c3f",
        pattern: "(-[DJPX]\\w+(\\.\\w+)*.*|-[DJPX])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/PlainTextSplitter.java",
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
        index: 580usize,
        id: "89e8df70ba2527e2",
        pattern: "((DEFAULT)|((RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?/?(L|U)?)))",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/security/kerberos/KerberosShortNamer.java",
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
        index: 2350usize,
        id: "b8157f7dd0f3aa2e",
        pattern: "([1-9]\\d*) ?((?:[nμm]?s)|m|h|d)?",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/extension/TimeoutDurationParser.java",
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
        index: 722usize,
        id: "c38eb653e743f9c4",
        pattern: "(.+?)(?:\\.(\\w+))?\\.\\w+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/grid/core-impl/src/extensions/LoaderScripts.java",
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
        index: 2466usize,
        id: "b86cc9dca983c174",
        pattern: "([^&=]+)(=?)([^&]+)?",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/web/util/UriComponentsBuilder.java",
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
        index: 2481usize,
        id: "95be55817fa05069",
        pattern: "([^/@]+)(/([^/@]+))?(@([^/@]+))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-auth/src/main/java/org/apache/hadoop/security/authentication/util/KerberosName.java",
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
        index: 2731usize,
        id: "f70eb0d4609190d2",
        pattern: "(\\d+)(\\.\\d+\\.\\d+(?:\\.\\d+)?)?\\+(\\d+(?:\\.\\d+)?)(@([a-f0-9]{32}))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/Jdk.java",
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
        index: 2440usize,
        id: "f0cdd530c2cafa5c",
        pattern: "([\\w*]+)(?:\\s+([\\w*]+))?\\s*\\{([^}]+)\\}",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-impl/src/main/java/org/apache/maven/impl/cache/CacheSelectorParser.java",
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
        index: 2729usize,
        id: "bf72337dce1ea53b",
        pattern: "(\\d+)(?:[^\\d]+(\\d+))?(?:[^\\d]+(\\d+))?.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/tasks/tasks-core/jira/src/com/intellij/tasks/jira/JiraVersion.java",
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
        index: 2472usize,
        id: "f426fa02457bd59d",
        pattern: "([^-]+)(?:-((:?alpha|beta|rc)[0-9]+))?(?:-SNAPSHOT)?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/Build.java",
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
        index: 1352usize,
        id: "e383716cd3382edf",
        pattern: "(?<parentIdentifier>.+)\\[(?<indices>(\\d+)(\\.\\.\\d+)?(\\s*,\\s*(\\d+)(\\.\\.\\d+)?)*)]",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-engine/src/main/java/org/junit/platform/engine/discovery/IterationSelector.java",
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
        index: 2737usize,
        id: "77ef83a28058c9a9",
        pattern: "(\\d+):(\\d+)(:(\\d+))?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.security.jgss/share/classes/sun/security/krb5/Config.java",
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
        index: 2745usize,
        id: "22092d4fb73aaee0",
        pattern: "(\\d+)\\.(\\d+)\\.(\\d+)(?:-(alpha\\d+|beta\\d+|rc\\d+|SNAPSHOT))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools/src/main/java/org/elasticsearch/gradle/Version.java",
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
        index: 2734usize,
        id: "e7118c8139214452",
        pattern: "(\\d+)-(?:ea|rc)\\+(\\d+)(@([a-f0-9]{32}))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/Jdk.java",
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
        index: 2371usize,
        id: "100640f06c42e9a4",
        pattern: "([A-Z]{3})\\s*,\\s*(\\d{3})\\s*,\\s*(\\d+)\\s*,?\\s*(\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2})?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/util/Currency.java",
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
        index: 2465usize,
        id: "987f42d6e9420991",
        pattern: "([^$]*)(\\$(\\d*))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/security/kerberos/KerberosRule.java",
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
        index: 2480usize,
        id: "470c23f50a89fd28",
        pattern: "([^/@]*)(/([^/@]*))?@([^/@]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/security/kerberos/KerberosName.java",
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
        index: 2489usize,
        id: "f2f2dc80b86f484b",
        pattern: "([^:,]*)(?::(?:([0-9]*)|(?:([0-9]*)-([0-9]*))))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/GetOffsetShell.java",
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
        index: 651usize,
        id: "c08867f5ca64c81c",
        pattern: "(.*):\\[(\\*|\\d+(,\\d+)*)]",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/web/cors/CorsConfiguration.java",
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
        index: 2713usize,
        id: "b3b96ccfc32d63d3",
        pattern: "(\\d)(u\\d+)\\+(b\\d+?)(@([a-f0-9]{32}))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/Jdk.java",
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
        index: 748usize,
        id: "9d074b7c6cde3d2a",
        pattern: "(0|[1-9]\\d*)(\\.(0|[1-9]\\d*))*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/mapper-version/src/main/java/org/elasticsearch/xpack/versionfield/VersionEncoder.java",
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
        index: 3073usize,
        id: "bee20bc800a3b015",
        pattern: "(http://|https://)[\\w-]+(\\.[\\w-]+)*(:[\\d]{2,5})?",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/UriUtils.java",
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
        index: 1422usize,
        id: "8c515eb33f58786a",
        pattern: "(?U)(\\p{L}\\p{M}*)+('?(\\p{L}\\p{M}*)+)?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/IdentifierSplitter.java",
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
        index: 2767usize,
        id: "c04d859334b3f859",
        pattern: "(\\d+\\.\\d+\\s+){3}\\d+/\\d+\\s+\\d+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/monitor/os/OsProbe.java",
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
        index: 8049usize,
        id: "1910842c56324292",
        pattern: "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}(:\\d+)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/net/NetUtils.java",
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
        index: 8212usize,
        id: "f9b2368f89015830",
        pattern: "\\s*(\\d+)\\s*:?\\s*(\\w+)\\s*(.*)(?://(.*))?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/utils/IdealGraphVisualizer/Data/src/main/java/com/sun/hotspot/igv/data/InputMethod.java",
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
        index: 8202usize,
        id: "1a1911842ecf6936",
        pattern: "\\s*([\\S&&[^:,]]*)(:([\\S&&[^,]]*))?\\s*(,(.*))?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/security/SecureRandom.java",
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
        index: 8170usize,
        id: "0d604c4883494f4f",
        pattern: "\\s*((DEFAULT)|(RULE:\\[(\\d*):([^\\]]*)](\\(([^)]*)\\))?(s/([^/]*)/([^/]*)/(g)?)?))/?(L)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-auth/src/main/java/org/apache/hadoop/security/authentication/util/KerberosName.java",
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
        index: 3415usize,
        id: "2f54f9d3d75ccee8",
        pattern: ".* +(?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?):(?<scope>[^ ]*)(?<optional> \\(optional\\))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/dependency/DependencyParser.java",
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
        index: 8210usize,
        id: "eb558fa64987949a",
        pattern: "\\s*(\\S+\\s+)*?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 3414usize,
        id: "c670cbd211a31fd9",
        pattern: ".* (?<groupId>.*?):(?<artifactId>.*?):(?<type>.*?):(?:(?<classifier>.*?):)?(?<version>.*?) in the shaded jar",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/shade/ShadeParser.java",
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
    fn setup_rust_760a7e595313b659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_760A7E595313B659,
        GROUP_NAME,
        "count_rust_p_l_0_9_760a7e595313b659"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_760a7e595313b659)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_760a7e595313b659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_760a7e595313b659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_760a7e595313b659)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_760a7e595313b659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_760a7e595313b659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_760a7e595313b659)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_760a7e595313b659)]
    #[bench::space_run(args = (8usize), setup = setup_rust_760a7e595313b659)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_760a7e595313b659)]
    #[bench::alternating(args = (10usize), setup = setup_rust_760a7e595313b659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_760a7e595313b659)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_760a7e595313b659)]
    fn rust_760a7e595313b659(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_760a7e595313b659"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_760a7e595313b659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_760A7E595313B659,
        GROUP_NAME,
        "count_rust_p_l_0_9_760a7e595313b659"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_760a7e595313b659)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_760a7e595313b659)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_760a7e595313b659)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_760a7e595313b659)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_760a7e595313b659)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_760a7e595313b659)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_760a7e595313b659)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_760a7e595313b659)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_760a7e595313b659)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_760a7e595313b659)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_760a7e595313b659)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_760a7e595313b659)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_760a7e595313b659)]
    fn reference_760a7e595313b659(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_760a7e595313b659"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d758fbc93c964c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D758FBC93C964C3F,
        GROUP_NAME,
        "count_java_djpx_w_w_djpx_d758fbc93c964c3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d758fbc93c964c3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d758fbc93c964c3f)]
    fn native_d758fbc93c964c3f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d758fbc93c964c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d758fbc93c964c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D758FBC93C964C3F,
        GROUP_NAME,
        "count_rust_djpx_w_w_djpx_d758fbc93c964c3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d758fbc93c964c3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d758fbc93c964c3f)]
    fn rust_d758fbc93c964c3f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d758fbc93c964c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d758fbc93c964c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D758FBC93C964C3F,
        GROUP_NAME,
        "count_rust_djpx_w_w_djpx_d758fbc93c964c3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d758fbc93c964c3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d758fbc93c964c3f)]
    fn reference_d758fbc93c964c3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d758fbc93c964c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89e8df70ba2527e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89E8DF70BA2527E2,
        GROUP_NAME,
        "count_java_default_rule_d_s_89e8df70ba2527e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89e8df70ba2527e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89e8df70ba2527e2)]
    fn native_89e8df70ba2527e2(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89e8df70ba2527e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89e8df70ba2527e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89E8DF70BA2527E2,
        GROUP_NAME,
        "count_rust_default_rule_d_s_89e8df70ba2527e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89e8df70ba2527e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89e8df70ba2527e2)]
    fn rust_89e8df70ba2527e2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89e8df70ba2527e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89e8df70ba2527e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89E8DF70BA2527E2,
        GROUP_NAME,
        "count_rust_default_rule_d_s_89e8df70ba2527e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89e8df70ba2527e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89e8df70ba2527e2)]
    fn reference_89e8df70ba2527e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89e8df70ba2527e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8157f7dd0f3aa2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8157F7DD0F3AA2E,
        GROUP_NAME,
        "count_java_1_9_d_n_b8157f7dd0f3aa2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8157f7dd0f3aa2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8157f7dd0f3aa2e)]
    fn native_b8157f7dd0f3aa2e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8157f7dd0f3aa2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8157f7dd0f3aa2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8157F7DD0F3AA2E,
        GROUP_NAME,
        "count_rust_1_9_d_n_b8157f7dd0f3aa2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8157f7dd0f3aa2e)]
    fn rust_b8157f7dd0f3aa2e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8157f7dd0f3aa2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8157f7dd0f3aa2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8157F7DD0F3AA2E,
        GROUP_NAME,
        "count_rust_1_9_d_n_b8157f7dd0f3aa2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8157f7dd0f3aa2e)]
    fn reference_b8157f7dd0f3aa2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8157f7dd0f3aa2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c38eb653e743f9c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C38EB653E743F9C4, GROUP_NAME, "count_java_w_w_c38eb653e743f9c4")]
    #[bench::empty(args = (0usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c38eb653e743f9c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c38eb653e743f9c4)]
    fn native_c38eb653e743f9c4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c38eb653e743f9c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c38eb653e743f9c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C38EB653E743F9C4, GROUP_NAME, "count_rust_w_w_c38eb653e743f9c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c38eb653e743f9c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c38eb653e743f9c4)]
    fn rust_c38eb653e743f9c4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c38eb653e743f9c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c38eb653e743f9c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C38EB653E743F9C4,
        GROUP_NAME,
        "count_rust_w_w_c38eb653e743f9c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c38eb653e743f9c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c38eb653e743f9c4)]
    fn reference_c38eb653e743f9c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c38eb653e743f9c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b86cc9dca983c174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B86CC9DCA983C174,
        GROUP_NAME,
        "count_rust_pattern_b86cc9dca983c174"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b86cc9dca983c174)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b86cc9dca983c174)]
    fn rust_b86cc9dca983c174(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b86cc9dca983c174"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b86cc9dca983c174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B86CC9DCA983C174,
        GROUP_NAME,
        "count_rust_pattern_b86cc9dca983c174"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b86cc9dca983c174)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b86cc9dca983c174)]
    fn reference_b86cc9dca983c174(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b86cc9dca983c174"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95be55817fa05069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95BE55817FA05069,
        GROUP_NAME,
        "count_rust_pattern_95be55817fa05069"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95be55817fa05069)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95be55817fa05069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95be55817fa05069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95be55817fa05069)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95be55817fa05069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95be55817fa05069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95be55817fa05069)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95be55817fa05069)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95be55817fa05069)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95be55817fa05069)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95be55817fa05069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95be55817fa05069)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95be55817fa05069)]
    fn rust_95be55817fa05069(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95be55817fa05069"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95be55817fa05069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95BE55817FA05069,
        GROUP_NAME,
        "count_rust_pattern_95be55817fa05069"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95be55817fa05069)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95be55817fa05069)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95be55817fa05069)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95be55817fa05069)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95be55817fa05069)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95be55817fa05069)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95be55817fa05069)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95be55817fa05069)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95be55817fa05069)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95be55817fa05069)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95be55817fa05069)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95be55817fa05069)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95be55817fa05069)]
    fn reference_95be55817fa05069(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95be55817fa05069"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f70eb0d4609190d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F70EB0D4609190D2,
        GROUP_NAME,
        "count_java_d_d_d_d_f70eb0d4609190d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f70eb0d4609190d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f70eb0d4609190d2)]
    fn native_f70eb0d4609190d2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f70eb0d4609190d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f70eb0d4609190d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F70EB0D4609190D2,
        GROUP_NAME,
        "count_rust_d_d_d_d_f70eb0d4609190d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f70eb0d4609190d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f70eb0d4609190d2)]
    fn rust_f70eb0d4609190d2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f70eb0d4609190d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f70eb0d4609190d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F70EB0D4609190D2,
        GROUP_NAME,
        "count_rust_d_d_d_d_f70eb0d4609190d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f70eb0d4609190d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f70eb0d4609190d2)]
    fn reference_f70eb0d4609190d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f70eb0d4609190d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0cdd530c2cafa5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0CDD530C2CAFA5C,
        GROUP_NAME,
        "count_java_w_s_w_s_f0cdd530c2cafa5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0cdd530c2cafa5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0cdd530c2cafa5c)]
    fn native_f0cdd530c2cafa5c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0cdd530c2cafa5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0cdd530c2cafa5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0CDD530C2CAFA5C,
        GROUP_NAME,
        "count_rust_w_s_w_s_f0cdd530c2cafa5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0cdd530c2cafa5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0cdd530c2cafa5c)]
    fn rust_f0cdd530c2cafa5c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0cdd530c2cafa5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0cdd530c2cafa5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0CDD530C2CAFA5C,
        GROUP_NAME,
        "count_rust_w_s_w_s_f0cdd530c2cafa5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0cdd530c2cafa5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0cdd530c2cafa5c)]
    fn reference_f0cdd530c2cafa5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0cdd530c2cafa5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf72337dce1ea53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF72337DCE1EA53B,
        GROUP_NAME,
        "count_java_d_d_d_d_bf72337dce1ea53b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf72337dce1ea53b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf72337dce1ea53b)]
    fn native_bf72337dce1ea53b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf72337dce1ea53b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf72337dce1ea53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF72337DCE1EA53B,
        GROUP_NAME,
        "count_rust_d_d_d_d_bf72337dce1ea53b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf72337dce1ea53b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf72337dce1ea53b)]
    fn rust_bf72337dce1ea53b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf72337dce1ea53b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf72337dce1ea53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF72337DCE1EA53B,
        GROUP_NAME,
        "count_rust_d_d_d_d_bf72337dce1ea53b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf72337dce1ea53b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf72337dce1ea53b)]
    fn reference_bf72337dce1ea53b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf72337dce1ea53b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f426fa02457bd59d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F426FA02457BD59D,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_0_f426fa02457bd59d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f426fa02457bd59d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f426fa02457bd59d)]
    fn rust_f426fa02457bd59d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f426fa02457bd59d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f426fa02457bd59d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F426FA02457BD59D,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_0_f426fa02457bd59d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f426fa02457bd59d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f426fa02457bd59d)]
    fn reference_f426fa02457bd59d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f426fa02457bd59d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e383716cd3382edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E383716CD3382EDF,
        GROUP_NAME,
        "count_java_parentidentifier_indices_d_d_e383716cd3382edf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e383716cd3382edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e383716cd3382edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e383716cd3382edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e383716cd3382edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e383716cd3382edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e383716cd3382edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e383716cd3382edf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e383716cd3382edf)]
    #[bench::space_run(args = (8usize), setup = setup_native_e383716cd3382edf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e383716cd3382edf)]
    #[bench::alternating(args = (10usize), setup = setup_native_e383716cd3382edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e383716cd3382edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e383716cd3382edf)]
    fn native_e383716cd3382edf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e383716cd3382edf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e383716cd3382edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E383716CD3382EDF,
        GROUP_NAME,
        "count_rust_parentidentifier_indices_d_d_e383716cd3382edf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e383716cd3382edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e383716cd3382edf)]
    fn rust_e383716cd3382edf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e383716cd3382edf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e383716cd3382edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E383716CD3382EDF,
        GROUP_NAME,
        "count_rust_parentidentifier_indices_d_d_e383716cd3382edf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e383716cd3382edf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e383716cd3382edf)]
    fn reference_e383716cd3382edf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e383716cd3382edf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77ef83a28058c9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77EF83A28058C9A9,
        GROUP_NAME,
        "count_java_d_d_d_77ef83a28058c9a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77ef83a28058c9a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77ef83a28058c9a9)]
    fn native_77ef83a28058c9a9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77ef83a28058c9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77ef83a28058c9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77EF83A28058C9A9, GROUP_NAME, "count_rust_d_d_d_77ef83a28058c9a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77ef83a28058c9a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77ef83a28058c9a9)]
    fn rust_77ef83a28058c9a9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77ef83a28058c9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77ef83a28058c9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77EF83A28058C9A9,
        GROUP_NAME,
        "count_rust_d_d_d_77ef83a28058c9a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77ef83a28058c9a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77ef83a28058c9a9)]
    fn reference_77ef83a28058c9a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77ef83a28058c9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22092d4fb73aaee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22092D4FB73AAEE0,
        GROUP_NAME,
        "count_java_d_d_d_alpha_22092d4fb73aaee0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::space_run(args = (8usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::alternating(args = (10usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22092d4fb73aaee0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22092d4fb73aaee0)]
    fn native_22092d4fb73aaee0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22092d4fb73aaee0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22092d4fb73aaee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22092D4FB73AAEE0,
        GROUP_NAME,
        "count_rust_d_d_d_alpha_22092d4fb73aaee0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22092d4fb73aaee0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22092d4fb73aaee0)]
    fn rust_22092d4fb73aaee0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22092d4fb73aaee0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22092d4fb73aaee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22092D4FB73AAEE0,
        GROUP_NAME,
        "count_rust_d_d_d_alpha_22092d4fb73aaee0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22092d4fb73aaee0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22092d4fb73aaee0)]
    fn reference_22092d4fb73aaee0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22092d4fb73aaee0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7118c8139214452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7118C8139214452,
        GROUP_NAME,
        "count_java_d_ea_rc_d_e7118c8139214452"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7118c8139214452)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7118c8139214452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7118c8139214452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7118c8139214452)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7118c8139214452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7118c8139214452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7118c8139214452)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7118c8139214452)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7118c8139214452)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7118c8139214452)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7118c8139214452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7118c8139214452)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7118c8139214452)]
    fn native_e7118c8139214452(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7118c8139214452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7118c8139214452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7118C8139214452,
        GROUP_NAME,
        "count_rust_d_ea_rc_d_e7118c8139214452"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7118c8139214452)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7118c8139214452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7118c8139214452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7118c8139214452)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7118c8139214452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7118c8139214452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7118c8139214452)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7118c8139214452)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7118c8139214452)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7118c8139214452)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7118c8139214452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7118c8139214452)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7118c8139214452)]
    fn rust_e7118c8139214452(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7118c8139214452"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7118c8139214452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7118C8139214452,
        GROUP_NAME,
        "count_rust_d_ea_rc_d_e7118c8139214452"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7118c8139214452)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7118c8139214452)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7118c8139214452)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7118c8139214452)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7118c8139214452)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7118c8139214452)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7118c8139214452)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7118c8139214452)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7118c8139214452)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7118c8139214452)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7118c8139214452)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7118c8139214452)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7118c8139214452)]
    fn reference_e7118c8139214452(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7118c8139214452"
        );
        std::hint::black_box(result)
    }
    fn setup_native_100640f06c42e9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_100640F06C42E9A4,
        GROUP_NAME,
        "count_java_a_z_3_s_100640f06c42e9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_100640f06c42e9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_100640f06c42e9a4)]
    fn native_100640f06c42e9a4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_100640f06c42e9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_100640f06c42e9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_100640F06C42E9A4,
        GROUP_NAME,
        "count_rust_a_z_3_s_100640f06c42e9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_100640f06c42e9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_100640f06c42e9a4)]
    fn rust_100640f06c42e9a4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_100640f06c42e9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_100640f06c42e9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_100640F06C42E9A4,
        GROUP_NAME,
        "count_rust_a_z_3_s_100640f06c42e9a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_100640f06c42e9a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_100640f06c42e9a4)]
    fn reference_100640f06c42e9a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_100640f06c42e9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_987f42d6e9420991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_987F42D6E9420991, GROUP_NAME, "count_java_d_987f42d6e9420991")]
    #[bench::empty(args = (0usize), setup = setup_native_987f42d6e9420991)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_987f42d6e9420991)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_987f42d6e9420991)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_987f42d6e9420991)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_987f42d6e9420991)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_987f42d6e9420991)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_987f42d6e9420991)]
    #[bench::zero_run(args = (7usize), setup = setup_native_987f42d6e9420991)]
    #[bench::space_run(args = (8usize), setup = setup_native_987f42d6e9420991)]
    #[bench::newline_run(args = (9usize), setup = setup_native_987f42d6e9420991)]
    #[bench::alternating(args = (10usize), setup = setup_native_987f42d6e9420991)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_987f42d6e9420991)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_987f42d6e9420991)]
    fn native_987f42d6e9420991(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_987f42d6e9420991"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_987f42d6e9420991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_987F42D6E9420991, GROUP_NAME, "count_rust_d_987f42d6e9420991")]
    #[bench::empty(args = (0usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::space_run(args = (8usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::alternating(args = (10usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_987f42d6e9420991)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_987f42d6e9420991)]
    fn rust_987f42d6e9420991(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_987f42d6e9420991"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_987f42d6e9420991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_987F42D6E9420991,
        GROUP_NAME,
        "count_rust_d_987f42d6e9420991"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_987f42d6e9420991)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_987f42d6e9420991)]
    fn reference_987f42d6e9420991(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_987f42d6e9420991"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470c23f50a89fd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470C23F50A89FD28,
        GROUP_NAME,
        "count_rust_pattern_470c23f50a89fd28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470c23f50a89fd28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470c23f50a89fd28)]
    fn rust_470c23f50a89fd28(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470c23f50a89fd28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470c23f50a89fd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470C23F50A89FD28,
        GROUP_NAME,
        "count_rust_pattern_470c23f50a89fd28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470c23f50a89fd28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470c23f50a89fd28)]
    fn reference_470c23f50a89fd28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470c23f50a89fd28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2f2dc80b86f484b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2F2DC80B86F484B,
        GROUP_NAME,
        "count_rust_0_9_0_9_f2f2dc80b86f484b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2f2dc80b86f484b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2f2dc80b86f484b)]
    fn rust_f2f2dc80b86f484b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2f2dc80b86f484b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2f2dc80b86f484b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2F2DC80B86F484B,
        GROUP_NAME,
        "count_rust_0_9_0_9_f2f2dc80b86f484b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2f2dc80b86f484b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2f2dc80b86f484b)]
    fn reference_f2f2dc80b86f484b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2f2dc80b86f484b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c08867f5ca64c81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C08867F5CA64C81C, GROUP_NAME, "count_java_d_d_c08867f5ca64c81c")]
    #[bench::empty(args = (0usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c08867f5ca64c81c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c08867f5ca64c81c)]
    fn native_c08867f5ca64c81c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c08867f5ca64c81c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c08867f5ca64c81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C08867F5CA64C81C, GROUP_NAME, "count_rust_d_d_c08867f5ca64c81c")]
    #[bench::empty(args = (0usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c08867f5ca64c81c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c08867f5ca64c81c)]
    fn rust_c08867f5ca64c81c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c08867f5ca64c81c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c08867f5ca64c81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C08867F5CA64C81C,
        GROUP_NAME,
        "count_rust_d_d_c08867f5ca64c81c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c08867f5ca64c81c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c08867f5ca64c81c)]
    fn reference_c08867f5ca64c81c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c08867f5ca64c81c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3b96ccfc32d63d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3B96CCFC32D63D3,
        GROUP_NAME,
        "count_java_d_u_d_b_b3b96ccfc32d63d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3b96ccfc32d63d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3b96ccfc32d63d3)]
    fn native_b3b96ccfc32d63d3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3b96ccfc32d63d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3b96ccfc32d63d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3B96CCFC32D63D3,
        GROUP_NAME,
        "count_rust_d_u_d_b_b3b96ccfc32d63d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3b96ccfc32d63d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3b96ccfc32d63d3)]
    fn rust_b3b96ccfc32d63d3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3b96ccfc32d63d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3b96ccfc32d63d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3B96CCFC32D63D3,
        GROUP_NAME,
        "count_rust_d_u_d_b_b3b96ccfc32d63d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3b96ccfc32d63d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3b96ccfc32d63d3)]
    fn reference_b3b96ccfc32d63d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3b96ccfc32d63d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d074b7c6cde3d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D074B7C6CDE3D2A,
        GROUP_NAME,
        "count_java_0_1_9_d_9d074b7c6cde3d2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d074b7c6cde3d2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d074b7c6cde3d2a)]
    fn native_9d074b7c6cde3d2a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d074b7c6cde3d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d074b7c6cde3d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D074B7C6CDE3D2A,
        GROUP_NAME,
        "count_rust_0_1_9_d_9d074b7c6cde3d2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d074b7c6cde3d2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d074b7c6cde3d2a)]
    fn rust_9d074b7c6cde3d2a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d074b7c6cde3d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d074b7c6cde3d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D074B7C6CDE3D2A,
        GROUP_NAME,
        "count_rust_0_1_9_d_9d074b7c6cde3d2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d074b7c6cde3d2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d074b7c6cde3d2a)]
    fn reference_9d074b7c6cde3d2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d074b7c6cde3d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bee20bc800a3b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEE20BC800A3B015,
        GROUP_NAME,
        "count_java_http_https_w_w_bee20bc800a3b015"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::space_run(args = (8usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::alternating(args = (10usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bee20bc800a3b015)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bee20bc800a3b015)]
    fn native_bee20bc800a3b015(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bee20bc800a3b015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bee20bc800a3b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEE20BC800A3B015,
        GROUP_NAME,
        "count_rust_http_https_w_w_bee20bc800a3b015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bee20bc800a3b015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bee20bc800a3b015)]
    fn rust_bee20bc800a3b015(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bee20bc800a3b015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bee20bc800a3b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEE20BC800A3B015,
        GROUP_NAME,
        "count_rust_http_https_w_w_bee20bc800a3b015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bee20bc800a3b015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bee20bc800a3b015)]
    fn reference_bee20bc800a3b015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bee20bc800a3b015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c515eb33f58786a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C515EB33F58786A,
        GROUP_NAME,
        "count_rust_u_p_l_p_8c515eb33f58786a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c515eb33f58786a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c515eb33f58786a)]
    fn rust_8c515eb33f58786a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c515eb33f58786a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c515eb33f58786a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C515EB33F58786A,
        GROUP_NAME,
        "count_rust_u_p_l_p_8c515eb33f58786a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c515eb33f58786a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c515eb33f58786a)]
    fn reference_8c515eb33f58786a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c515eb33f58786a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c04d859334b3f859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C04D859334B3F859,
        GROUP_NAME,
        "count_java_d_d_s_3_c04d859334b3f859"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c04d859334b3f859)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c04d859334b3f859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c04d859334b3f859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c04d859334b3f859)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c04d859334b3f859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c04d859334b3f859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c04d859334b3f859)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c04d859334b3f859)]
    #[bench::space_run(args = (8usize), setup = setup_native_c04d859334b3f859)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c04d859334b3f859)]
    #[bench::alternating(args = (10usize), setup = setup_native_c04d859334b3f859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c04d859334b3f859)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c04d859334b3f859)]
    fn native_c04d859334b3f859(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c04d859334b3f859"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c04d859334b3f859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C04D859334B3F859,
        GROUP_NAME,
        "count_rust_d_d_s_3_c04d859334b3f859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c04d859334b3f859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c04d859334b3f859)]
    fn rust_c04d859334b3f859(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c04d859334b3f859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c04d859334b3f859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C04D859334B3F859,
        GROUP_NAME,
        "count_rust_d_d_s_3_c04d859334b3f859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c04d859334b3f859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c04d859334b3f859)]
    fn reference_c04d859334b3f859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c04d859334b3f859"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1910842c56324292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1910842C56324292,
        GROUP_NAME,
        "count_java_d_1_3_d_1910842c56324292"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1910842c56324292)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1910842c56324292)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1910842c56324292)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1910842c56324292)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1910842c56324292)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1910842c56324292)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1910842c56324292)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1910842c56324292)]
    #[bench::space_run(args = (8usize), setup = setup_native_1910842c56324292)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1910842c56324292)]
    #[bench::alternating(args = (10usize), setup = setup_native_1910842c56324292)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1910842c56324292)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1910842c56324292)]
    fn native_1910842c56324292(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1910842c56324292"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1910842c56324292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1910842C56324292,
        GROUP_NAME,
        "count_rust_d_1_3_d_1910842c56324292"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1910842c56324292)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1910842c56324292)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1910842c56324292)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1910842c56324292)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1910842c56324292)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1910842c56324292)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1910842c56324292)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1910842c56324292)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1910842c56324292)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1910842c56324292)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1910842c56324292)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1910842c56324292)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1910842c56324292)]
    fn rust_1910842c56324292(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1910842c56324292"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1910842c56324292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1910842C56324292,
        GROUP_NAME,
        "count_rust_d_1_3_d_1910842c56324292"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1910842c56324292)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1910842c56324292)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1910842c56324292)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1910842c56324292)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1910842c56324292)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1910842c56324292)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1910842c56324292)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1910842c56324292)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1910842c56324292)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1910842c56324292)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1910842c56324292)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1910842c56324292)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1910842c56324292)]
    fn reference_1910842c56324292(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1910842c56324292"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9b2368f89015830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9B2368F89015830,
        GROUP_NAME,
        "count_java_s_d_s_s_f9b2368f89015830"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9b2368f89015830)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9b2368f89015830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9b2368f89015830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9b2368f89015830)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9b2368f89015830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9b2368f89015830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9b2368f89015830)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9b2368f89015830)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9b2368f89015830)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9b2368f89015830)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9b2368f89015830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9b2368f89015830)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9b2368f89015830)]
    fn native_f9b2368f89015830(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9b2368f89015830"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9b2368f89015830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9B2368F89015830,
        GROUP_NAME,
        "count_rust_s_d_s_s_f9b2368f89015830"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9b2368f89015830)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9b2368f89015830)]
    fn rust_f9b2368f89015830(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9b2368f89015830"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9b2368f89015830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9B2368F89015830,
        GROUP_NAME,
        "count_rust_s_d_s_s_f9b2368f89015830"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9b2368f89015830)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9b2368f89015830)]
    fn reference_f9b2368f89015830(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9b2368f89015830"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a1911842ecf6936(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A1911842ECF6936,
        GROUP_NAME,
        "count_java_s_s_s_s_1a1911842ecf6936"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a1911842ecf6936)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a1911842ecf6936)]
    fn native_1a1911842ecf6936(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a1911842ecf6936"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a1911842ecf6936(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A1911842ECF6936,
        GROUP_NAME,
        "count_rust_s_s_s_s_1a1911842ecf6936"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a1911842ecf6936)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a1911842ecf6936)]
    fn rust_1a1911842ecf6936(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a1911842ecf6936"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a1911842ecf6936(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A1911842ECF6936,
        GROUP_NAME,
        "count_rust_s_s_s_s_1a1911842ecf6936"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a1911842ecf6936)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a1911842ecf6936)]
    fn reference_1a1911842ecf6936(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a1911842ecf6936"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d604c4883494f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D604C4883494F4F,
        GROUP_NAME,
        "count_java_s_default_rule_d_0d604c4883494f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d604c4883494f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d604c4883494f4f)]
    fn native_0d604c4883494f4f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d604c4883494f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d604c4883494f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D604C4883494F4F,
        GROUP_NAME,
        "count_rust_s_default_rule_d_0d604c4883494f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d604c4883494f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d604c4883494f4f)]
    fn rust_0d604c4883494f4f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d604c4883494f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d604c4883494f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D604C4883494F4F,
        GROUP_NAME,
        "count_rust_s_default_rule_d_0d604c4883494f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d604c4883494f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d604c4883494f4f)]
    fn reference_0d604c4883494f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d604c4883494f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f54f9d3d75ccee8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F54F9D3D75CCEE8,
        GROUP_NAME,
        "count_java_groupid_artifactid_type_clas_2f54f9d3d75ccee8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f54f9d3d75ccee8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f54f9d3d75ccee8)]
    fn native_2f54f9d3d75ccee8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f54f9d3d75ccee8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f54f9d3d75ccee8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F54F9D3D75CCEE8,
        GROUP_NAME,
        "count_rust_groupid_artifactid_type_clas_2f54f9d3d75ccee8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f54f9d3d75ccee8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f54f9d3d75ccee8)]
    fn rust_2f54f9d3d75ccee8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f54f9d3d75ccee8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f54f9d3d75ccee8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F54F9D3D75CCEE8,
        GROUP_NAME,
        "count_rust_groupid_artifactid_type_clas_2f54f9d3d75ccee8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f54f9d3d75ccee8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f54f9d3d75ccee8)]
    fn reference_2f54f9d3d75ccee8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f54f9d3d75ccee8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb558fa64987949a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB558FA64987949A,
        GROUP_NAME,
        "count_java_s_s_s_eb558fa64987949a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb558fa64987949a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb558fa64987949a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb558fa64987949a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb558fa64987949a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb558fa64987949a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb558fa64987949a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb558fa64987949a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb558fa64987949a)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb558fa64987949a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb558fa64987949a)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb558fa64987949a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb558fa64987949a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb558fa64987949a)]
    fn native_eb558fa64987949a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb558fa64987949a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb558fa64987949a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB558FA64987949A, GROUP_NAME, "count_rust_s_s_s_eb558fa64987949a")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb558fa64987949a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb558fa64987949a)]
    fn rust_eb558fa64987949a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb558fa64987949a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb558fa64987949a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB558FA64987949A,
        GROUP_NAME,
        "count_rust_s_s_s_eb558fa64987949a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb558fa64987949a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb558fa64987949a)]
    fn reference_eb558fa64987949a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb558fa64987949a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c670cbd211a31fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C670CBD211A31FD9,
        GROUP_NAME,
        "count_java_groupid_artifactid_type_clas_c670cbd211a31fd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c670cbd211a31fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c670cbd211a31fd9)]
    fn native_c670cbd211a31fd9(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c670cbd211a31fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c670cbd211a31fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C670CBD211A31FD9,
        GROUP_NAME,
        "count_rust_groupid_artifactid_type_clas_c670cbd211a31fd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c670cbd211a31fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c670cbd211a31fd9)]
    fn rust_c670cbd211a31fd9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c670cbd211a31fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c670cbd211a31fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C670CBD211A31FD9,
        GROUP_NAME,
        "count_rust_groupid_artifactid_type_clas_c670cbd211a31fd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c670cbd211a31fd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c670cbd211a31fd9)]
    fn reference_c670cbd211a31fd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c670cbd211a31fd9"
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
                criterion::BenchmarkId::new(RUST_760A7E595313B659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_760a7e595313b659(regime);
                    bencher.iter(|| rust_760a7e595313b659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_760A7E595313B659.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_760a7e595313b659(regime);
                    bencher.iter(|| reference_760a7e595313b659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D758FBC93C964C3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d758fbc93c964c3f(regime);
                    bencher.iter(|| native_d758fbc93c964c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D758FBC93C964C3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d758fbc93c964c3f(regime);
                    bencher.iter(|| rust_d758fbc93c964c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D758FBC93C964C3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d758fbc93c964c3f(regime);
                    bencher.iter(|| reference_d758fbc93c964c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89E8DF70BA2527E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89e8df70ba2527e2(regime);
                    bencher.iter(|| native_89e8df70ba2527e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89E8DF70BA2527E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89e8df70ba2527e2(regime);
                    bencher.iter(|| rust_89e8df70ba2527e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89E8DF70BA2527E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89e8df70ba2527e2(regime);
                    bencher.iter(|| reference_89e8df70ba2527e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8157F7DD0F3AA2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8157f7dd0f3aa2e(regime);
                    bencher.iter(|| native_b8157f7dd0f3aa2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8157F7DD0F3AA2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8157f7dd0f3aa2e(regime);
                    bencher.iter(|| rust_b8157f7dd0f3aa2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8157F7DD0F3AA2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8157f7dd0f3aa2e(regime);
                    bencher.iter(|| reference_b8157f7dd0f3aa2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C38EB653E743F9C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c38eb653e743f9c4(regime);
                    bencher.iter(|| native_c38eb653e743f9c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C38EB653E743F9C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c38eb653e743f9c4(regime);
                    bencher.iter(|| rust_c38eb653e743f9c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C38EB653E743F9C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c38eb653e743f9c4(regime);
                    bencher.iter(|| reference_c38eb653e743f9c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B86CC9DCA983C174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b86cc9dca983c174(regime);
                    bencher.iter(|| rust_b86cc9dca983c174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B86CC9DCA983C174.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b86cc9dca983c174(regime);
                    bencher.iter(|| reference_b86cc9dca983c174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95BE55817FA05069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95be55817fa05069(regime);
                    bencher.iter(|| rust_95be55817fa05069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95BE55817FA05069.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95be55817fa05069(regime);
                    bencher.iter(|| reference_95be55817fa05069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F70EB0D4609190D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f70eb0d4609190d2(regime);
                    bencher.iter(|| native_f70eb0d4609190d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F70EB0D4609190D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f70eb0d4609190d2(regime);
                    bencher.iter(|| rust_f70eb0d4609190d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F70EB0D4609190D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f70eb0d4609190d2(regime);
                    bencher.iter(|| reference_f70eb0d4609190d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0CDD530C2CAFA5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0cdd530c2cafa5c(regime);
                    bencher.iter(|| native_f0cdd530c2cafa5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0CDD530C2CAFA5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0cdd530c2cafa5c(regime);
                    bencher.iter(|| rust_f0cdd530c2cafa5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0CDD530C2CAFA5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0cdd530c2cafa5c(regime);
                    bencher.iter(|| reference_f0cdd530c2cafa5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF72337DCE1EA53B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf72337dce1ea53b(regime);
                    bencher.iter(|| native_bf72337dce1ea53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF72337DCE1EA53B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf72337dce1ea53b(regime);
                    bencher.iter(|| rust_bf72337dce1ea53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF72337DCE1EA53B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf72337dce1ea53b(regime);
                    bencher.iter(|| reference_bf72337dce1ea53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F426FA02457BD59D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f426fa02457bd59d(regime);
                    bencher.iter(|| rust_f426fa02457bd59d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F426FA02457BD59D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f426fa02457bd59d(regime);
                    bencher.iter(|| reference_f426fa02457bd59d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E383716CD3382EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e383716cd3382edf(regime);
                    bencher.iter(|| native_e383716cd3382edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E383716CD3382EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e383716cd3382edf(regime);
                    bencher.iter(|| rust_e383716cd3382edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E383716CD3382EDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e383716cd3382edf(regime);
                    bencher.iter(|| reference_e383716cd3382edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77EF83A28058C9A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77ef83a28058c9a9(regime);
                    bencher.iter(|| native_77ef83a28058c9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77EF83A28058C9A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77ef83a28058c9a9(regime);
                    bencher.iter(|| rust_77ef83a28058c9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77EF83A28058C9A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77ef83a28058c9a9(regime);
                    bencher.iter(|| reference_77ef83a28058c9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22092D4FB73AAEE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22092d4fb73aaee0(regime);
                    bencher.iter(|| native_22092d4fb73aaee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22092D4FB73AAEE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22092d4fb73aaee0(regime);
                    bencher.iter(|| rust_22092d4fb73aaee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22092D4FB73AAEE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22092d4fb73aaee0(regime);
                    bencher.iter(|| reference_22092d4fb73aaee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7118C8139214452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7118c8139214452(regime);
                    bencher.iter(|| native_e7118c8139214452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7118C8139214452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7118c8139214452(regime);
                    bencher.iter(|| rust_e7118c8139214452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7118C8139214452.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7118c8139214452(regime);
                    bencher.iter(|| reference_e7118c8139214452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_100640F06C42E9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_100640f06c42e9a4(regime);
                    bencher.iter(|| native_100640f06c42e9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_100640F06C42E9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_100640f06c42e9a4(regime);
                    bencher.iter(|| rust_100640f06c42e9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_100640F06C42E9A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_100640f06c42e9a4(regime);
                    bencher.iter(|| reference_100640f06c42e9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_987F42D6E9420991.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_987f42d6e9420991(regime);
                    bencher.iter(|| native_987f42d6e9420991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_987F42D6E9420991.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_987f42d6e9420991(regime);
                    bencher.iter(|| rust_987f42d6e9420991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_987F42D6E9420991.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_987f42d6e9420991(regime);
                    bencher.iter(|| reference_987f42d6e9420991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470C23F50A89FD28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470c23f50a89fd28(regime);
                    bencher.iter(|| rust_470c23f50a89fd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470C23F50A89FD28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470c23f50a89fd28(regime);
                    bencher.iter(|| reference_470c23f50a89fd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2F2DC80B86F484B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2f2dc80b86f484b(regime);
                    bencher.iter(|| rust_f2f2dc80b86f484b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2F2DC80B86F484B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2f2dc80b86f484b(regime);
                    bencher.iter(|| reference_f2f2dc80b86f484b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C08867F5CA64C81C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c08867f5ca64c81c(regime);
                    bencher.iter(|| native_c08867f5ca64c81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C08867F5CA64C81C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c08867f5ca64c81c(regime);
                    bencher.iter(|| rust_c08867f5ca64c81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C08867F5CA64C81C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c08867f5ca64c81c(regime);
                    bencher.iter(|| reference_c08867f5ca64c81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3B96CCFC32D63D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3b96ccfc32d63d3(regime);
                    bencher.iter(|| native_b3b96ccfc32d63d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3B96CCFC32D63D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3b96ccfc32d63d3(regime);
                    bencher.iter(|| rust_b3b96ccfc32d63d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3B96CCFC32D63D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3b96ccfc32d63d3(regime);
                    bencher.iter(|| reference_b3b96ccfc32d63d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D074B7C6CDE3D2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d074b7c6cde3d2a(regime);
                    bencher.iter(|| native_9d074b7c6cde3d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D074B7C6CDE3D2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d074b7c6cde3d2a(regime);
                    bencher.iter(|| rust_9d074b7c6cde3d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D074B7C6CDE3D2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d074b7c6cde3d2a(regime);
                    bencher.iter(|| reference_9d074b7c6cde3d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEE20BC800A3B015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bee20bc800a3b015(regime);
                    bencher.iter(|| native_bee20bc800a3b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEE20BC800A3B015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bee20bc800a3b015(regime);
                    bencher.iter(|| rust_bee20bc800a3b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEE20BC800A3B015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bee20bc800a3b015(regime);
                    bencher.iter(|| reference_bee20bc800a3b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C515EB33F58786A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c515eb33f58786a(regime);
                    bencher.iter(|| rust_8c515eb33f58786a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C515EB33F58786A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c515eb33f58786a(regime);
                    bencher.iter(|| reference_8c515eb33f58786a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C04D859334B3F859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c04d859334b3f859(regime);
                    bencher.iter(|| native_c04d859334b3f859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C04D859334B3F859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c04d859334b3f859(regime);
                    bencher.iter(|| rust_c04d859334b3f859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C04D859334B3F859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c04d859334b3f859(regime);
                    bencher.iter(|| reference_c04d859334b3f859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1910842C56324292.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1910842c56324292(regime);
                    bencher.iter(|| native_1910842c56324292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1910842C56324292.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1910842c56324292(regime);
                    bencher.iter(|| rust_1910842c56324292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1910842C56324292.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1910842c56324292(regime);
                    bencher.iter(|| reference_1910842c56324292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9B2368F89015830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9b2368f89015830(regime);
                    bencher.iter(|| native_f9b2368f89015830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9B2368F89015830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9b2368f89015830(regime);
                    bencher.iter(|| rust_f9b2368f89015830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9B2368F89015830.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9b2368f89015830(regime);
                    bencher.iter(|| reference_f9b2368f89015830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A1911842ECF6936.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a1911842ecf6936(regime);
                    bencher.iter(|| native_1a1911842ecf6936(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A1911842ECF6936.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a1911842ecf6936(regime);
                    bencher.iter(|| rust_1a1911842ecf6936(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A1911842ECF6936.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a1911842ecf6936(regime);
                    bencher.iter(|| reference_1a1911842ecf6936(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D604C4883494F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d604c4883494f4f(regime);
                    bencher.iter(|| native_0d604c4883494f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D604C4883494F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d604c4883494f4f(regime);
                    bencher.iter(|| rust_0d604c4883494f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D604C4883494F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d604c4883494f4f(regime);
                    bencher.iter(|| reference_0d604c4883494f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F54F9D3D75CCEE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f54f9d3d75ccee8(regime);
                    bencher.iter(|| native_2f54f9d3d75ccee8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F54F9D3D75CCEE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f54f9d3d75ccee8(regime);
                    bencher.iter(|| rust_2f54f9d3d75ccee8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F54F9D3D75CCEE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f54f9d3d75ccee8(regime);
                    bencher.iter(|| reference_2f54f9d3d75ccee8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB558FA64987949A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb558fa64987949a(regime);
                    bencher.iter(|| native_eb558fa64987949a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB558FA64987949A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb558fa64987949a(regime);
                    bencher.iter(|| rust_eb558fa64987949a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB558FA64987949A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb558fa64987949a(regime);
                    bencher.iter(|| reference_eb558fa64987949a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C670CBD211A31FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c670cbd211a31fd9(regime);
                    bencher.iter(|| native_c670cbd211a31fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C670CBD211A31FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c670cbd211a31fd9(regime);
                    bencher.iter(|| rust_c670cbd211a31fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C670CBD211A31FD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c670cbd211a31fd9(regime);
                    bencher.iter(|| reference_c670cbd211a31fd9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_760A7E595313B659 , REFERENCE_760A7E595313B659 , NATIVE_D758FBC93C964C3F , RUST_D758FBC93C964C3F , REFERENCE_D758FBC93C964C3F , NATIVE_89E8DF70BA2527E2 , RUST_89E8DF70BA2527E2 , REFERENCE_89E8DF70BA2527E2 , NATIVE_B8157F7DD0F3AA2E , RUST_B8157F7DD0F3AA2E , REFERENCE_B8157F7DD0F3AA2E , NATIVE_C38EB653E743F9C4 , RUST_C38EB653E743F9C4 , REFERENCE_C38EB653E743F9C4 , RUST_B86CC9DCA983C174 , REFERENCE_B86CC9DCA983C174 , RUST_95BE55817FA05069 , REFERENCE_95BE55817FA05069 , NATIVE_F70EB0D4609190D2 , RUST_F70EB0D4609190D2 , REFERENCE_F70EB0D4609190D2 , NATIVE_F0CDD530C2CAFA5C , RUST_F0CDD530C2CAFA5C , REFERENCE_F0CDD530C2CAFA5C , NATIVE_BF72337DCE1EA53B , RUST_BF72337DCE1EA53B , REFERENCE_BF72337DCE1EA53B , RUST_F426FA02457BD59D , REFERENCE_F426FA02457BD59D , NATIVE_E383716CD3382EDF , RUST_E383716CD3382EDF , REFERENCE_E383716CD3382EDF , NATIVE_77EF83A28058C9A9 , RUST_77EF83A28058C9A9 , REFERENCE_77EF83A28058C9A9 , NATIVE_22092D4FB73AAEE0 , RUST_22092D4FB73AAEE0 , REFERENCE_22092D4FB73AAEE0 , NATIVE_E7118C8139214452 , RUST_E7118C8139214452 , REFERENCE_E7118C8139214452 , NATIVE_100640F06C42E9A4 , RUST_100640F06C42E9A4 , REFERENCE_100640F06C42E9A4 , NATIVE_987F42D6E9420991 , RUST_987F42D6E9420991 , REFERENCE_987F42D6E9420991 , RUST_470C23F50A89FD28 , REFERENCE_470C23F50A89FD28 , RUST_F2F2DC80B86F484B , REFERENCE_F2F2DC80B86F484B , NATIVE_C08867F5CA64C81C , RUST_C08867F5CA64C81C , REFERENCE_C08867F5CA64C81C , NATIVE_B3B96CCFC32D63D3 , RUST_B3B96CCFC32D63D3 , REFERENCE_B3B96CCFC32D63D3 , NATIVE_9D074B7C6CDE3D2A , RUST_9D074B7C6CDE3D2A , REFERENCE_9D074B7C6CDE3D2A , NATIVE_BEE20BC800A3B015 , RUST_BEE20BC800A3B015 , REFERENCE_BEE20BC800A3B015 , RUST_8C515EB33F58786A , REFERENCE_8C515EB33F58786A , NATIVE_C04D859334B3F859 , RUST_C04D859334B3F859 , REFERENCE_C04D859334B3F859 , NATIVE_1910842C56324292 , RUST_1910842C56324292 , REFERENCE_1910842C56324292 , NATIVE_F9B2368F89015830 , RUST_F9B2368F89015830 , REFERENCE_F9B2368F89015830 , NATIVE_1A1911842ECF6936 , RUST_1A1911842ECF6936 , REFERENCE_1A1911842ECF6936 , NATIVE_0D604C4883494F4F , RUST_0D604C4883494F4F , REFERENCE_0D604C4883494F4F , NATIVE_2F54F9D3D75CCEE8 , RUST_2F54F9D3D75CCEE8 , REFERENCE_2F54F9D3D75CCEE8 , NATIVE_EB558FA64987949A , RUST_EB558FA64987949A , REFERENCE_EB558FA64987949A , NATIVE_C670CBD211A31FD9 , RUST_C670CBD211A31FD9 , REFERENCE_C670CBD211A31FD9] , } , } ,);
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
