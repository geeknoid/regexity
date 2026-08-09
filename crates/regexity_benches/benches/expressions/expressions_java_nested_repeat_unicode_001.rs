//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_unicode_001";
regexity::regex!(
    Native0,
    ".*bundles \"(?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)\".*",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    ".*bundles \"(?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)\".*",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    ".*maven-dependency-plugin:[^:]+:tree .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    ".*maven-dependency-plugin:[^:]+:tree .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    ".*maven-dependency-plugin:[^:]+:copy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    ".*maven-dependency-plugin:[^:]+:copy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    ".*:shade \\((?:shade-flink|shade-dist|default)\\) @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    ".*:shade \\((?:shade-flink|shade-dist|default)\\) @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*(?<const>0|[0-9]+[mu]?s)|\\s*((p(?<perc>[0-9]+)(\\((?<rw>r|w|rw|wr)\\))?)?|(?<constbase>0|[0-9]+[mu]?s))\\s*(([*]\\s*(?<mod>[0-9.]+))?\\s*(?<modkind>[*^]\\s*attempts?)?)?\\s*",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\s*(?<const>0|[0-9]+[mu]?s)|\\s*((p(?<perc>[0-9]+)(\\((?<rw>r|w|rw|wr)\\))?)?|(?<constbase>0|[0-9]+[mu]?s))\\s*(([*]\\s*(?<mod>[0-9.]+))?\\s*(?<modkind>[*^]\\s*attempts?)?)?\\s*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\s*(?:(?:ht|f)tps?://|mailto:)[\\p{L}\\p{N}][\\p{L}\\p{N}\\p{Zs}\\.\\#@\\$%\\+&;:\\-_~,\\?=/!\\(\\)]*+\\s*",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\s*(?:(?:ht|f)tps?://|mailto:)[\\p{L}\\p{N}][\\p{L}\\p{N}\\p{Zs}\\.\\#@\\$%\\+&;:\\-_~,\\?=/!\\(\\)]*+\\s*",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "((\\d+)d)?\\s*((\\d+)h)?\\s*((\\d+)m)?\\s*((\\d+)s)?",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "((\\d+)d)?\\s*((\\d+)h)?\\s*((\\d+)m)?\\s*((\\d+)s)?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\s*(?<min>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<wait>[^=]+))(\\s*<=\\s*(?<max>0|[0-9]+[mu]?s))?",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(\\s*(?<min>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<wait>[^=]+))(\\s*<=\\s*(?<max>0|[0-9]+[mu]?s))?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(\\s*(?<minmin>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<min>[^=]+)([(]?\\s*<=\\s*(?<maxmin>0|[0-9]+[mu]?s)\\s*[)]?)?\\s*[.]{3})?(\\s*(?<max>[^=]+))(\\s*<=\\s*(?<maxmax>0|[0-9]+[mu]?s))?",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(\\s*(?<minmin>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<min>[^=]+)([(]?\\s*<=\\s*(?<maxmin>0|[0-9]+[mu]?s)\\s*[)]?)?\\s*[.]{3})?(\\s*(?<max>[^=]+))(\\s*<=\\s*(?<maxmax>0|[0-9]+[mu]?s))?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*/)?(\\.|%2e|%2E){1,2}(/.*)?", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*/)?(\\.|%2e|%2E){1,2}(/.*)?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?i)(\\{@docRoot *}/?)?(.*)", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?i)(\\{@docRoot *}/?)?(.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([^:]+?)?(?:\\:(\\d+))?", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([^:]+?)?(?:\\:(\\d+))?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:(?<declaringClass>.+)#)?(?<method>.+)\\((?<parameters>.*)\\)",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:(?<declaringClass>.+)#)?(?<method>.+)\\((?<parameters>.*)\\)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?:iterations=(\\-?[0-9]*),)?password=(.*)",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?:iterations=(\\-?[0-9]*),)?password=(.*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[se]?\\d+([-\\s].*)?", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[se]?\\d+([-\\s].*)?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "v?(\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:[\\-+]+([a-zA-Z0-9_]+(?:-[a-zA-Z0-9]+)*))?",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "v?(\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:[\\-+]+([a-zA-Z0-9_]+(?:-[a-zA-Z0-9]+)*))?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    ".maven-deploy-plugin:.*:deploy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    ".maven-deploy-plugin:.*:deploy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "data:([^,;]+/[^,;]+)(;charset[=:][^,;]+)?(;base64)?,(.+)",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "data:([^,;]+/[^,;]+)(;charset[=:][^,;]+)?(;base64)?,(.+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "0(,(\\d+)(,\\d+)*)( .+)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "0(,(\\d+)(,\\d+)*)( .+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\$\\{([^}]+?)(?:\\s*\\|\\s*(\\S+)\\s*)?\\}",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\$\\{([^}]+?)(?:\\s*\\|\\s*(\\S+)\\s*)?\\}",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:\\.(\\d+))?(.*)",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:\\.(\\d+))?(.*)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\$\\{([^}]*?):(([^}]*?):)?([^}]*?)\\}",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\$\\{([^}]*?):(([^}]*?):)?([^}]*?)\\}",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "slave-(.*)\\.log(\\.[0-9]+)?", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "slave-(.*)\\.log(\\.[0-9]+)?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "From:\\s+(.*?)\\s*(?:<(.*)>\\s*)?",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "From:\\s+(.*?)\\s*(?:<(.*)>\\s*)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "/\\-\\d+( .*)?", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "/\\-\\d+( .*)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "data:[^,;]+/[^,;]+(?:;charset[=:][^,;]+)?(;base64)?,(.+)",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "data:[^,;]+/[^,;]+(?:;charset[=:][^,;]+)?(;base64)?,(.+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "gs://(([^/]+)(/(.+)?)?)?", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "gs://(([^/]+)(/(.+)?)?)?", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "P((\\d+)Y)?((\\d+)M)?((\\d+)D)?(T((\\d+)H)?((\\d+)M)?((\\d+)S)?)?",
    dialect = Java
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "P((\\d+)Y)?((\\d+)M)?((\\d+)D)?(T((\\d+)H)?((\\d+)M)?((\\d+)S)?)?",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "RESET(\\s+(?<key>[^'\\s]+)\\s*)?\\s*;?",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "RESET(\\s+(?<key>[^'\\s]+)\\s*)?\\s*;?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "SET(\\s+(?<key>[^'\\s]+)\\s*=\\s*('(?<quotedVal>[^']*)'|(?<val>[^;\\s]+)))?\\s*;?",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "SET(\\s+(?<key>[^'\\s]+)\\s*=\\s*('(?<quotedVal>[^']*)'|(?<val>[^;\\s]+)))?\\s*;?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "L([^;]*/)?([^/]+;)", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "L([^;]*/)?([^/]+;)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3511usize,
        id: "4d0fd6388ff54d23",
        pattern: ".*bundles \"(?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)\".*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/notice/NoticeParser.java",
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
        index: 3518usize,
        id: "56964d16ab640692",
        pattern: ".*maven-dependency-plugin:[^:]+:tree .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/dependency/DependencyParser.java",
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
        index: 3517usize,
        id: "aff79476a972da99",
        pattern: ".*maven-dependency-plugin:[^:]+:copy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/dependency/DependencyParser.java",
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
        index: 3447usize,
        id: "992b7d026dccc509",
        pattern: ".*:shade \\((?:shade-flink|shade-dist|default)\\) @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/shade/ShadeParser.java",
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
        index: 8186usize,
        id: "7b615caa06295125",
        pattern: "\\s*(?<const>0|[0-9]+[mu]?s)|\\s*((p(?<perc>[0-9]+)(\\((?<rw>r|w|rw|wr)\\))?)?|(?<constbase>0|[0-9]+[mu]?s))\\s*(([*]\\s*(?<mod>[0-9.]+))?\\s*(?<modkind>[*^]\\s*attempts?)?)?\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/TimeoutStrategy.java",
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
        index: 8183usize,
        id: "75ea7cf074ca19c4",
        pattern: "\\s*(?:(?:ht|f)tps?://|mailto:)[\\p{L}\\p{N}][\\p{L}\\p{N}\\p{Zs}\\.\\#@\\$%\\+&;:\\-_~,\\?=/!\\(\\)]*+\\s*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 595usize,
        id: "e148ef978f2ea1f6",
        pattern: "((\\d+)d)?\\s*((\\d+)h)?\\s*((\\d+)m)?\\s*((\\d+)s)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.security.jgss/share/classes/sun/security/krb5/Config.java",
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
        index: 2823usize,
        id: "9cdb8d056ac821a2",
        pattern: "(\\s*(?<min>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<wait>[^=]+))(\\s*<=\\s*(?<max>0|[0-9]+[mu]?s))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/TimeoutStrategy.java",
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
        index: 2824usize,
        id: "bb1316094dd24a88",
        pattern: "(\\s*(?<minmin>0|[0-9]+[mu]?s)\\s*<=)?(\\s*(?<min>[^=]+)([(]?\\s*<=\\s*(?<maxmin>0|[0-9]+[mu]?s)\\s*[)]?)?\\s*[.]{3})?(\\s*(?<max>[^=]+))(\\s*<=\\s*(?<maxmax>0|[0-9]+[mu]?s))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/RetryStrategy.java",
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
        index: 663usize,
        id: "f9f4a28404cbe273",
        pattern: "(.*/)?(\\.|%2e|%2E){1,2}(/.*)?",
        engine: "Java Pattern",
        url: "https://github.com/square/retrofit/blob/3ca1229c3361ec6753608c91d20fe6d04566a241/retrofit/src/main/java/retrofit2/RequestBuilder.java",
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
        index: 1459usize,
        id: "a1432bced0e4eeb7",
        pattern: "(?i)(\\{@docRoot *}/?)?(.*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.javadoc/share/classes/jdk/javadoc/internal/doclint/Checker.java",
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
        index: 2495usize,
        id: "d165175b6de86d1c",
        pattern: "([^:]+?)?(?:\\:(\\d+))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/ha/SshFenceByTcpPort.java",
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
        index: 859usize,
        id: "ffbeedf474cb1338",
        pattern: "(?:(?<declaringClass>.+)#)?(?<method>.+)\\((?<parameters>.*)\\)",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/discovery/MethodSegmentResolver.java",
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
        index: 1102usize,
        id: "298ee5d1504393cd",
        pattern: "(?:iterations=(\\-?[0-9]*),)?password=(.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/ConfigCommand.java",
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
        index: 6219usize,
        id: "6ee0a9a6390f0a03",
        pattern: "[se]?\\d+([-\\s].*)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 13872usize,
        id: "1895d06e7100ca60",
        pattern: "v?(\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:[\\-+]+([a-zA-Z0-9_]+(?:-[a-zA-Z0-9]+)*))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools/src/main/java/org/elasticsearch/gradle/Version.java",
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
        index: 3557usize,
        id: "55b7c56e9d841d0c",
        pattern: ".maven-deploy-plugin:.*:deploy .* @ (?<module>[^ _]+)(?:_[0-9.]+)? --.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/deploy/DeployParser.java",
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
        index: 13184usize,
        id: "5dbbd51b993ff521",
        pattern: "data:([^,;]+/[^,;]+)(;charset[=:][^,;]+)?(;base64)?,(.+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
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
        index: 3680usize,
        id: "480e4379c7b280aa",
        pattern: "0(,(\\d+)(,\\d+)*)( .+)",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/scheduler/CronTab.java",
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
        index: 869usize,
        id: "cf9668332b718c89",
        pattern: "(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/mapper-version/src/main/java/org/elasticsearch/xpack/versionfield/VersionEncoder.java",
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
        index: 6314usize,
        id: "7876124988c73e1e",
        pattern: "\\$\\{([^}]+?)(?:\\s*\\|\\s*(\\S+)\\s*)?\\}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/broker/oidc/mappers/UsernameTemplateMapper.java",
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
        index: 13323usize,
        id: "764aa8d1df3cd640",
        pattern: "git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?(?:\\.(\\d+))?(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/config/GitVersion.java",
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
        index: 6311usize,
        id: "6d19cb49ba610f58",
        pattern: "\\$\\{([^}]*?):(([^}]*?):)?([^}]*?)\\}",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/config/ConfigTransformer.java",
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
        index: 13745usize,
        id: "87b48ab09cbdf9a7",
        pattern: "slave-(.*)\\.log(\\.[0-9]+)?",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/Computer.java",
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
        index: 4846usize,
        id: "f5e15362283f760f",
        pattern: "From:\\s+(.*?)\\s*(?:<(.*)>\\s*)?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/PatchFileHeaderParser.java",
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
        index: 3608usize,
        id: "015dd9b8cfa8144e",
        pattern: "/\\-\\d+( .*)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 13185usize,
        id: "616e942537b78acb",
        pattern: "data:[^,;]+/[^,;]+(?:;charset[=:][^,;]+)?(;base64)?,(.+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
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
        index: 13341usize,
        id: "8ac89039abba58b0",
        pattern: "gs://(([^/]+)(/(.+)?)?)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-cloud-storage-project/hadoop-gcp/src/main/java/org/apache/hadoop/fs/gs/StorageResourceId.java",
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
        index: 5044usize,
        id: "cb3aa3f31ee97801",
        pattern: "P((\\d+)Y)?((\\d+)M)?((\\d+)D)?(T((\\d+)H)?((\\d+)M)?((\\d+)S)?)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/Duration.java",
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
        index: 5103usize,
        id: "47a724be714ea8c8",
        pattern: "RESET(\\s+(?<key>[^'\\s]+)\\s*)?\\s*;?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/parse/ResetOperationParseStrategy.java",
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
        index: 5130usize,
        id: "3c138cba4e26df72",
        pattern: "SET(\\s+(?<key>[^'\\s]+)\\s*=\\s*('(?<quotedVal>[^']*)'|(?<val>[^;\\s]+)))?\\s*;?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/parse/SetOperationParseStrategy.java",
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
        index: 4925usize,
        id: "1749d3041aa6cdf9",
        pattern: "L([^;]*/)?([^/]+;)",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/Naming.java",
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
    fn setup_native_4d0fd6388ff54d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D0FD6388FF54D23,
        GROUP_NAME,
        "count_java_bundles_groupid_artifactid_c_4d0fd6388ff54d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d0fd6388ff54d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d0fd6388ff54d23)]
    fn native_4d0fd6388ff54d23(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d0fd6388ff54d23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d0fd6388ff54d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D0FD6388FF54D23,
        GROUP_NAME,
        "count_rust_bundles_groupid_artifactid_c_4d0fd6388ff54d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d0fd6388ff54d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d0fd6388ff54d23)]
    fn rust_4d0fd6388ff54d23(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d0fd6388ff54d23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d0fd6388ff54d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D0FD6388FF54D23,
        GROUP_NAME,
        "count_rust_bundles_groupid_artifactid_c_4d0fd6388ff54d23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d0fd6388ff54d23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d0fd6388ff54d23)]
    fn reference_4d0fd6388ff54d23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d0fd6388ff54d23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56964d16ab640692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56964D16AB640692,
        GROUP_NAME,
        "count_java_maven_dependency_plugin_tree_56964d16ab640692"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56964d16ab640692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56964d16ab640692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56964d16ab640692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56964d16ab640692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56964d16ab640692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56964d16ab640692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56964d16ab640692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56964d16ab640692)]
    #[bench::space_run(args = (8usize), setup = setup_native_56964d16ab640692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56964d16ab640692)]
    #[bench::alternating(args = (10usize), setup = setup_native_56964d16ab640692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56964d16ab640692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56964d16ab640692)]
    fn native_56964d16ab640692(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56964d16ab640692"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56964d16ab640692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56964D16AB640692,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_tree_56964d16ab640692"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56964d16ab640692)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56964d16ab640692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56964d16ab640692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56964d16ab640692)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56964d16ab640692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56964d16ab640692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56964d16ab640692)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56964d16ab640692)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56964d16ab640692)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56964d16ab640692)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56964d16ab640692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56964d16ab640692)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56964d16ab640692)]
    fn rust_56964d16ab640692(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56964d16ab640692"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56964d16ab640692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56964D16AB640692,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_tree_56964d16ab640692"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56964d16ab640692)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56964d16ab640692)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56964d16ab640692)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56964d16ab640692)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56964d16ab640692)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56964d16ab640692)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56964d16ab640692)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56964d16ab640692)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56964d16ab640692)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56964d16ab640692)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56964d16ab640692)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56964d16ab640692)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56964d16ab640692)]
    fn reference_56964d16ab640692(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56964d16ab640692"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aff79476a972da99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFF79476A972DA99,
        GROUP_NAME,
        "count_java_maven_dependency_plugin_copy_aff79476a972da99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aff79476a972da99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aff79476a972da99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aff79476a972da99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aff79476a972da99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aff79476a972da99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aff79476a972da99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aff79476a972da99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aff79476a972da99)]
    #[bench::space_run(args = (8usize), setup = setup_native_aff79476a972da99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aff79476a972da99)]
    #[bench::alternating(args = (10usize), setup = setup_native_aff79476a972da99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aff79476a972da99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aff79476a972da99)]
    fn native_aff79476a972da99(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aff79476a972da99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aff79476a972da99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFF79476A972DA99,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_copy_aff79476a972da99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aff79476a972da99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aff79476a972da99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aff79476a972da99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aff79476a972da99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aff79476a972da99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aff79476a972da99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aff79476a972da99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aff79476a972da99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aff79476a972da99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aff79476a972da99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aff79476a972da99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aff79476a972da99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aff79476a972da99)]
    fn rust_aff79476a972da99(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aff79476a972da99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aff79476a972da99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFF79476A972DA99,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_copy_aff79476a972da99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aff79476a972da99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aff79476a972da99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aff79476a972da99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aff79476a972da99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aff79476a972da99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aff79476a972da99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aff79476a972da99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aff79476a972da99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aff79476a972da99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aff79476a972da99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aff79476a972da99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aff79476a972da99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aff79476a972da99)]
    fn reference_aff79476a972da99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aff79476a972da99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_992b7d026dccc509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_992B7D026DCCC509,
        GROUP_NAME,
        "count_java_shade_shade_flink_shade_992b7d026dccc509"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_992b7d026dccc509)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_992b7d026dccc509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_992b7d026dccc509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_992b7d026dccc509)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_992b7d026dccc509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_992b7d026dccc509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_992b7d026dccc509)]
    #[bench::zero_run(args = (7usize), setup = setup_native_992b7d026dccc509)]
    #[bench::space_run(args = (8usize), setup = setup_native_992b7d026dccc509)]
    #[bench::newline_run(args = (9usize), setup = setup_native_992b7d026dccc509)]
    #[bench::alternating(args = (10usize), setup = setup_native_992b7d026dccc509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_992b7d026dccc509)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_992b7d026dccc509)]
    fn native_992b7d026dccc509(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_992b7d026dccc509"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_992b7d026dccc509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_992B7D026DCCC509,
        GROUP_NAME,
        "count_rust_shade_shade_flink_shade_992b7d026dccc509"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::space_run(args = (8usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::alternating(args = (10usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_992b7d026dccc509)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_992b7d026dccc509)]
    fn rust_992b7d026dccc509(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_992b7d026dccc509"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_992b7d026dccc509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_992B7D026DCCC509,
        GROUP_NAME,
        "count_rust_shade_shade_flink_shade_992b7d026dccc509"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_992b7d026dccc509)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_992b7d026dccc509)]
    fn reference_992b7d026dccc509(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_992b7d026dccc509"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b615caa06295125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B615CAA06295125,
        GROUP_NAME,
        "count_java_s_const_0_0_7b615caa06295125"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b615caa06295125)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b615caa06295125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b615caa06295125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b615caa06295125)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b615caa06295125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b615caa06295125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b615caa06295125)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b615caa06295125)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b615caa06295125)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b615caa06295125)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b615caa06295125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b615caa06295125)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b615caa06295125)]
    fn native_7b615caa06295125(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b615caa06295125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b615caa06295125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B615CAA06295125,
        GROUP_NAME,
        "count_rust_s_const_0_0_7b615caa06295125"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b615caa06295125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b615caa06295125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b615caa06295125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b615caa06295125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b615caa06295125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b615caa06295125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b615caa06295125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b615caa06295125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b615caa06295125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b615caa06295125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b615caa06295125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b615caa06295125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b615caa06295125)]
    fn rust_7b615caa06295125(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b615caa06295125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b615caa06295125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B615CAA06295125,
        GROUP_NAME,
        "count_rust_s_const_0_0_7b615caa06295125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b615caa06295125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b615caa06295125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b615caa06295125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b615caa06295125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b615caa06295125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b615caa06295125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b615caa06295125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b615caa06295125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b615caa06295125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b615caa06295125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b615caa06295125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b615caa06295125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b615caa06295125)]
    fn reference_7b615caa06295125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b615caa06295125"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75ea7cf074ca19c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75EA7CF074CA19C4,
        GROUP_NAME,
        "count_java_s_ht_f_tps_75ea7cf074ca19c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75ea7cf074ca19c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75ea7cf074ca19c4)]
    fn native_75ea7cf074ca19c4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75ea7cf074ca19c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75ea7cf074ca19c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75EA7CF074CA19C4,
        GROUP_NAME,
        "count_rust_s_ht_f_tps_75ea7cf074ca19c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75ea7cf074ca19c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75ea7cf074ca19c4)]
    fn rust_75ea7cf074ca19c4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75ea7cf074ca19c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ea7cf074ca19c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75EA7CF074CA19C4,
        GROUP_NAME,
        "count_rust_s_ht_f_tps_75ea7cf074ca19c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ea7cf074ca19c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ea7cf074ca19c4)]
    fn reference_75ea7cf074ca19c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ea7cf074ca19c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e148ef978f2ea1f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E148EF978F2EA1F6,
        GROUP_NAME,
        "count_java_d_d_s_d_e148ef978f2ea1f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e148ef978f2ea1f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e148ef978f2ea1f6)]
    fn native_e148ef978f2ea1f6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e148ef978f2ea1f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e148ef978f2ea1f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E148EF978F2EA1F6,
        GROUP_NAME,
        "count_rust_d_d_s_d_e148ef978f2ea1f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e148ef978f2ea1f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e148ef978f2ea1f6)]
    fn rust_e148ef978f2ea1f6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e148ef978f2ea1f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e148ef978f2ea1f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E148EF978F2EA1F6,
        GROUP_NAME,
        "count_rust_d_d_s_d_e148ef978f2ea1f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e148ef978f2ea1f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e148ef978f2ea1f6)]
    fn reference_e148ef978f2ea1f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e148ef978f2ea1f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cdb8d056ac821a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CDB8D056AC821A2,
        GROUP_NAME,
        "count_java_s_min_0_0_9cdb8d056ac821a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cdb8d056ac821a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cdb8d056ac821a2)]
    fn native_9cdb8d056ac821a2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cdb8d056ac821a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cdb8d056ac821a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CDB8D056AC821A2,
        GROUP_NAME,
        "count_rust_s_min_0_0_9cdb8d056ac821a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cdb8d056ac821a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cdb8d056ac821a2)]
    fn rust_9cdb8d056ac821a2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cdb8d056ac821a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cdb8d056ac821a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CDB8D056AC821A2,
        GROUP_NAME,
        "count_rust_s_min_0_0_9cdb8d056ac821a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cdb8d056ac821a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cdb8d056ac821a2)]
    fn reference_9cdb8d056ac821a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cdb8d056ac821a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb1316094dd24a88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB1316094DD24A88,
        GROUP_NAME,
        "count_java_s_minmin_0_0_bb1316094dd24a88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb1316094dd24a88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb1316094dd24a88)]
    fn native_bb1316094dd24a88(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb1316094dd24a88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb1316094dd24a88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB1316094DD24A88,
        GROUP_NAME,
        "count_rust_s_minmin_0_0_bb1316094dd24a88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb1316094dd24a88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb1316094dd24a88)]
    fn rust_bb1316094dd24a88(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb1316094dd24a88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb1316094dd24a88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB1316094DD24A88,
        GROUP_NAME,
        "count_rust_s_minmin_0_0_bb1316094dd24a88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb1316094dd24a88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb1316094dd24a88)]
    fn reference_bb1316094dd24a88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb1316094dd24a88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9f4a28404cbe273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9F4A28404CBE273,
        GROUP_NAME,
        "count_java_2e_2e_1_2_f9f4a28404cbe273"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9f4a28404cbe273)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9f4a28404cbe273)]
    fn native_f9f4a28404cbe273(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9f4a28404cbe273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9f4a28404cbe273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9F4A28404CBE273,
        GROUP_NAME,
        "count_rust_2e_2e_1_2_f9f4a28404cbe273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9f4a28404cbe273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9f4a28404cbe273)]
    fn rust_f9f4a28404cbe273(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9f4a28404cbe273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9f4a28404cbe273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9F4A28404CBE273,
        GROUP_NAME,
        "count_rust_2e_2e_1_2_f9f4a28404cbe273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9f4a28404cbe273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9f4a28404cbe273)]
    fn reference_f9f4a28404cbe273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9f4a28404cbe273"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1432bced0e4eeb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1432BCED0E4EEB7,
        GROUP_NAME,
        "count_java_i_docroot_a1432bced0e4eeb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1432bced0e4eeb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1432bced0e4eeb7)]
    fn native_a1432bced0e4eeb7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1432bced0e4eeb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1432bced0e4eeb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1432BCED0E4EEB7,
        GROUP_NAME,
        "count_rust_i_docroot_a1432bced0e4eeb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1432bced0e4eeb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1432bced0e4eeb7)]
    fn rust_a1432bced0e4eeb7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1432bced0e4eeb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1432bced0e4eeb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1432BCED0E4EEB7,
        GROUP_NAME,
        "count_rust_i_docroot_a1432bced0e4eeb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1432bced0e4eeb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1432bced0e4eeb7)]
    fn reference_a1432bced0e4eeb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1432bced0e4eeb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d165175b6de86d1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D165175B6DE86D1C, GROUP_NAME, "count_java_d_d165175b6de86d1c")]
    #[bench::empty(args = (0usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d165175b6de86d1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d165175b6de86d1c)]
    fn native_d165175b6de86d1c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d165175b6de86d1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d165175b6de86d1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D165175B6DE86D1C, GROUP_NAME, "count_rust_d_d165175b6de86d1c")]
    #[bench::empty(args = (0usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d165175b6de86d1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d165175b6de86d1c)]
    fn rust_d165175b6de86d1c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d165175b6de86d1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d165175b6de86d1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D165175B6DE86D1C,
        GROUP_NAME,
        "count_rust_d_d165175b6de86d1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d165175b6de86d1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d165175b6de86d1c)]
    fn reference_d165175b6de86d1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d165175b6de86d1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffbeedf474cb1338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFBEEDF474CB1338,
        GROUP_NAME,
        "count_java_declaringclass_method_parame_ffbeedf474cb1338"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffbeedf474cb1338)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffbeedf474cb1338)]
    fn native_ffbeedf474cb1338(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffbeedf474cb1338"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffbeedf474cb1338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFBEEDF474CB1338,
        GROUP_NAME,
        "count_rust_declaringclass_method_parame_ffbeedf474cb1338"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffbeedf474cb1338)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffbeedf474cb1338)]
    fn rust_ffbeedf474cb1338(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffbeedf474cb1338"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffbeedf474cb1338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFBEEDF474CB1338,
        GROUP_NAME,
        "count_rust_declaringclass_method_parame_ffbeedf474cb1338"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffbeedf474cb1338)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffbeedf474cb1338)]
    fn reference_ffbeedf474cb1338(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffbeedf474cb1338"
        );
        std::hint::black_box(result)
    }
    fn setup_native_298ee5d1504393cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_298EE5D1504393CD,
        GROUP_NAME,
        "count_java_iterations_0_9_password_298ee5d1504393cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_298ee5d1504393cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_298ee5d1504393cd)]
    fn native_298ee5d1504393cd(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_298ee5d1504393cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_298ee5d1504393cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_298EE5D1504393CD,
        GROUP_NAME,
        "count_rust_iterations_0_9_password_298ee5d1504393cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_298ee5d1504393cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_298ee5d1504393cd)]
    fn rust_298ee5d1504393cd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_298ee5d1504393cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_298ee5d1504393cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_298EE5D1504393CD,
        GROUP_NAME,
        "count_rust_iterations_0_9_password_298ee5d1504393cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_298ee5d1504393cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_298ee5d1504393cd)]
    fn reference_298ee5d1504393cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_298ee5d1504393cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ee0a9a6390f0a03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EE0A9A6390F0A03,
        GROUP_NAME,
        "count_java_se_d_s_6ee0a9a6390f0a03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ee0a9a6390f0a03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ee0a9a6390f0a03)]
    fn native_6ee0a9a6390f0a03(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ee0a9a6390f0a03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ee0a9a6390f0a03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EE0A9A6390F0A03,
        GROUP_NAME,
        "count_rust_se_d_s_6ee0a9a6390f0a03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ee0a9a6390f0a03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ee0a9a6390f0a03)]
    fn rust_6ee0a9a6390f0a03(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ee0a9a6390f0a03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ee0a9a6390f0a03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EE0A9A6390F0A03,
        GROUP_NAME,
        "count_rust_se_d_s_6ee0a9a6390f0a03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ee0a9a6390f0a03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ee0a9a6390f0a03)]
    fn reference_6ee0a9a6390f0a03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ee0a9a6390f0a03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1895d06e7100ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1895D06E7100CA60,
        GROUP_NAME,
        "count_java_v_d_d_d_1895d06e7100ca60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::space_run(args = (8usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::alternating(args = (10usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1895d06e7100ca60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1895d06e7100ca60)]
    fn native_1895d06e7100ca60(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1895d06e7100ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1895d06e7100ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1895D06E7100CA60,
        GROUP_NAME,
        "count_rust_v_d_d_d_1895d06e7100ca60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1895d06e7100ca60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1895d06e7100ca60)]
    fn rust_1895d06e7100ca60(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1895d06e7100ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1895d06e7100ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1895D06E7100CA60,
        GROUP_NAME,
        "count_rust_v_d_d_d_1895d06e7100ca60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1895d06e7100ca60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1895d06e7100ca60)]
    fn reference_1895d06e7100ca60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1895d06e7100ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55b7c56e9d841d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55B7C56E9D841D0C,
        GROUP_NAME,
        "count_java_maven_deploy_plugin_deploy_55b7c56e9d841d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55b7c56e9d841d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55b7c56e9d841d0c)]
    fn native_55b7c56e9d841d0c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55b7c56e9d841d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55b7c56e9d841d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55B7C56E9D841D0C,
        GROUP_NAME,
        "count_rust_maven_deploy_plugin_deploy_55b7c56e9d841d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55b7c56e9d841d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55b7c56e9d841d0c)]
    fn rust_55b7c56e9d841d0c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55b7c56e9d841d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55b7c56e9d841d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55B7C56E9D841D0C,
        GROUP_NAME,
        "count_rust_maven_deploy_plugin_deploy_55b7c56e9d841d0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55b7c56e9d841d0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55b7c56e9d841d0c)]
    fn reference_55b7c56e9d841d0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55b7c56e9d841d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dbbd51b993ff521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DBBD51B993FF521,
        GROUP_NAME,
        "count_java_data_charset_base64_5dbbd51b993ff521"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dbbd51b993ff521)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dbbd51b993ff521)]
    fn native_5dbbd51b993ff521(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dbbd51b993ff521"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dbbd51b993ff521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DBBD51B993FF521,
        GROUP_NAME,
        "count_rust_data_charset_base64_5dbbd51b993ff521"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dbbd51b993ff521)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dbbd51b993ff521)]
    fn rust_5dbbd51b993ff521(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dbbd51b993ff521"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dbbd51b993ff521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DBBD51B993FF521,
        GROUP_NAME,
        "count_rust_data_charset_base64_5dbbd51b993ff521"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dbbd51b993ff521)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dbbd51b993ff521)]
    fn reference_5dbbd51b993ff521(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dbbd51b993ff521"
        );
        std::hint::black_box(result)
    }
    fn setup_native_480e4379c7b280aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_480E4379C7B280AA,
        GROUP_NAME,
        "count_java_0_d_d_480e4379c7b280aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_480e4379c7b280aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_480e4379c7b280aa)]
    fn native_480e4379c7b280aa(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_480e4379c7b280aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_480e4379c7b280aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_480E4379C7B280AA, GROUP_NAME, "count_rust_0_d_d_480e4379c7b280aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_480e4379c7b280aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_480e4379c7b280aa)]
    fn rust_480e4379c7b280aa(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_480e4379c7b280aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_480e4379c7b280aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_480E4379C7B280AA,
        GROUP_NAME,
        "count_rust_0_d_d_480e4379c7b280aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_480e4379c7b280aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_480e4379c7b280aa)]
    fn reference_480e4379c7b280aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_480e4379c7b280aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf9668332b718c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF9668332B718C89,
        GROUP_NAME,
        "count_java_0_1_9_d_cf9668332b718c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf9668332b718c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf9668332b718c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf9668332b718c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf9668332b718c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf9668332b718c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf9668332b718c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf9668332b718c89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf9668332b718c89)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf9668332b718c89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf9668332b718c89)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf9668332b718c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf9668332b718c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf9668332b718c89)]
    fn native_cf9668332b718c89(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf9668332b718c89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf9668332b718c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF9668332B718C89,
        GROUP_NAME,
        "count_rust_0_1_9_d_cf9668332b718c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf9668332b718c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf9668332b718c89)]
    fn rust_cf9668332b718c89(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf9668332b718c89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf9668332b718c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF9668332B718C89,
        GROUP_NAME,
        "count_rust_0_1_9_d_cf9668332b718c89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf9668332b718c89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf9668332b718c89)]
    fn reference_cf9668332b718c89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf9668332b718c89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7876124988c73e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7876124988C73E1E,
        GROUP_NAME,
        "count_java_s_s_s_s_7876124988c73e1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7876124988c73e1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7876124988c73e1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7876124988c73e1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7876124988c73e1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7876124988c73e1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7876124988c73e1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7876124988c73e1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7876124988c73e1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7876124988c73e1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7876124988c73e1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7876124988c73e1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7876124988c73e1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7876124988c73e1e)]
    fn native_7876124988c73e1e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7876124988c73e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7876124988c73e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7876124988C73E1E,
        GROUP_NAME,
        "count_rust_s_s_s_s_7876124988c73e1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7876124988c73e1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7876124988c73e1e)]
    fn rust_7876124988c73e1e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7876124988c73e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7876124988c73e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7876124988C73E1E,
        GROUP_NAME,
        "count_rust_s_s_s_s_7876124988c73e1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7876124988c73e1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7876124988c73e1e)]
    fn reference_7876124988c73e1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7876124988c73e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_764aa8d1df3cd640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_764AA8D1DF3CD640,
        GROUP_NAME,
        "count_java_git_version_d_d_764aa8d1df3cd640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::space_run(args = (8usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::alternating(args = (10usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_764aa8d1df3cd640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_764aa8d1df3cd640)]
    fn native_764aa8d1df3cd640(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_764aa8d1df3cd640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_764aa8d1df3cd640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_764AA8D1DF3CD640,
        GROUP_NAME,
        "count_rust_git_version_d_d_764aa8d1df3cd640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_764aa8d1df3cd640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_764aa8d1df3cd640)]
    fn rust_764aa8d1df3cd640(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_764aa8d1df3cd640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_764aa8d1df3cd640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_764AA8D1DF3CD640,
        GROUP_NAME,
        "count_rust_git_version_d_d_764aa8d1df3cd640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_764aa8d1df3cd640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_764aa8d1df3cd640)]
    fn reference_764aa8d1df3cd640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_764aa8d1df3cd640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d19cb49ba610f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D19CB49BA610F58,
        GROUP_NAME,
        "count_rust_pattern_6d19cb49ba610f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d19cb49ba610f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d19cb49ba610f58)]
    fn rust_6d19cb49ba610f58(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d19cb49ba610f58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d19cb49ba610f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D19CB49BA610F58,
        GROUP_NAME,
        "count_rust_pattern_6d19cb49ba610f58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d19cb49ba610f58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d19cb49ba610f58)]
    fn reference_6d19cb49ba610f58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d19cb49ba610f58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87b48ab09cbdf9a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87B48AB09CBDF9A7,
        GROUP_NAME,
        "count_java_slave_log_0_9_87b48ab09cbdf9a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87b48ab09cbdf9a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87b48ab09cbdf9a7)]
    fn native_87b48ab09cbdf9a7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87b48ab09cbdf9a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87b48ab09cbdf9a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87B48AB09CBDF9A7,
        GROUP_NAME,
        "count_rust_slave_log_0_9_87b48ab09cbdf9a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87b48ab09cbdf9a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87b48ab09cbdf9a7)]
    fn rust_87b48ab09cbdf9a7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87b48ab09cbdf9a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87b48ab09cbdf9a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87B48AB09CBDF9A7,
        GROUP_NAME,
        "count_rust_slave_log_0_9_87b48ab09cbdf9a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87b48ab09cbdf9a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87b48ab09cbdf9a7)]
    fn reference_87b48ab09cbdf9a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87b48ab09cbdf9a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5e15362283f760f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5E15362283F760F,
        GROUP_NAME,
        "count_java_from_s_s_s_f5e15362283f760f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5e15362283f760f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5e15362283f760f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5e15362283f760f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5e15362283f760f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5e15362283f760f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5e15362283f760f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5e15362283f760f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5e15362283f760f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5e15362283f760f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5e15362283f760f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5e15362283f760f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5e15362283f760f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5e15362283f760f)]
    fn native_f5e15362283f760f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5e15362283f760f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5e15362283f760f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5E15362283F760F,
        GROUP_NAME,
        "count_rust_from_s_s_s_f5e15362283f760f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5e15362283f760f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5e15362283f760f)]
    fn rust_f5e15362283f760f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5e15362283f760f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5e15362283f760f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5E15362283F760F,
        GROUP_NAME,
        "count_rust_from_s_s_s_f5e15362283f760f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5e15362283f760f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5e15362283f760f)]
    fn reference_f5e15362283f760f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5e15362283f760f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_015dd9b8cfa8144e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_015DD9B8CFA8144E, GROUP_NAME, "count_java_d_015dd9b8cfa8144e")]
    #[bench::empty(args = (0usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::space_run(args = (8usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::alternating(args = (10usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_015dd9b8cfa8144e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_015dd9b8cfa8144e)]
    fn native_015dd9b8cfa8144e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_015dd9b8cfa8144e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_015dd9b8cfa8144e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_015DD9B8CFA8144E, GROUP_NAME, "count_rust_d_015dd9b8cfa8144e")]
    #[bench::empty(args = (0usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_015dd9b8cfa8144e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_015dd9b8cfa8144e)]
    fn rust_015dd9b8cfa8144e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_015dd9b8cfa8144e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_015dd9b8cfa8144e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_015DD9B8CFA8144E,
        GROUP_NAME,
        "count_rust_d_015dd9b8cfa8144e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_015dd9b8cfa8144e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_015dd9b8cfa8144e)]
    fn reference_015dd9b8cfa8144e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_015dd9b8cfa8144e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_616e942537b78acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_616E942537B78ACB,
        GROUP_NAME,
        "count_java_data_charset_base64_616e942537b78acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_616e942537b78acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_616e942537b78acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_616e942537b78acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_616e942537b78acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_616e942537b78acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_616e942537b78acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_616e942537b78acb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_616e942537b78acb)]
    #[bench::space_run(args = (8usize), setup = setup_native_616e942537b78acb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_616e942537b78acb)]
    #[bench::alternating(args = (10usize), setup = setup_native_616e942537b78acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_616e942537b78acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_616e942537b78acb)]
    fn native_616e942537b78acb(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_616e942537b78acb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_616e942537b78acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_616E942537B78ACB,
        GROUP_NAME,
        "count_rust_data_charset_base64_616e942537b78acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_616e942537b78acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_616e942537b78acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_616e942537b78acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_616e942537b78acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_616e942537b78acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_616e942537b78acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_616e942537b78acb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_616e942537b78acb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_616e942537b78acb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_616e942537b78acb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_616e942537b78acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_616e942537b78acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_616e942537b78acb)]
    fn rust_616e942537b78acb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_616e942537b78acb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_616e942537b78acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_616E942537B78ACB,
        GROUP_NAME,
        "count_rust_data_charset_base64_616e942537b78acb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_616e942537b78acb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_616e942537b78acb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_616e942537b78acb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_616e942537b78acb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_616e942537b78acb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_616e942537b78acb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_616e942537b78acb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_616e942537b78acb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_616e942537b78acb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_616e942537b78acb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_616e942537b78acb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_616e942537b78acb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_616e942537b78acb)]
    fn reference_616e942537b78acb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_616e942537b78acb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ac89039abba58b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8AC89039ABBA58B0, GROUP_NAME, "count_java_gs_8ac89039abba58b0")]
    #[bench::empty(args = (0usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ac89039abba58b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ac89039abba58b0)]
    fn native_8ac89039abba58b0(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ac89039abba58b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ac89039abba58b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8AC89039ABBA58B0, GROUP_NAME, "count_rust_gs_8ac89039abba58b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ac89039abba58b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ac89039abba58b0)]
    fn rust_8ac89039abba58b0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ac89039abba58b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ac89039abba58b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AC89039ABBA58B0,
        GROUP_NAME,
        "count_rust_gs_8ac89039abba58b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ac89039abba58b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ac89039abba58b0)]
    fn reference_8ac89039abba58b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ac89039abba58b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb3aa3f31ee97801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB3AA3F31EE97801,
        GROUP_NAME,
        "count_java_p_d_y_d_cb3aa3f31ee97801"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb3aa3f31ee97801)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb3aa3f31ee97801)]
    fn native_cb3aa3f31ee97801(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb3aa3f31ee97801"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb3aa3f31ee97801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB3AA3F31EE97801,
        GROUP_NAME,
        "count_rust_p_d_y_d_cb3aa3f31ee97801"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb3aa3f31ee97801)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb3aa3f31ee97801)]
    fn rust_cb3aa3f31ee97801(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb3aa3f31ee97801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb3aa3f31ee97801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB3AA3F31EE97801,
        GROUP_NAME,
        "count_rust_p_d_y_d_cb3aa3f31ee97801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb3aa3f31ee97801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb3aa3f31ee97801)]
    fn reference_cb3aa3f31ee97801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb3aa3f31ee97801"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47a724be714ea8c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47A724BE714EA8C8,
        GROUP_NAME,
        "count_java_reset_s_key_s_47a724be714ea8c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47a724be714ea8c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47a724be714ea8c8)]
    fn native_47a724be714ea8c8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47a724be714ea8c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47a724be714ea8c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47A724BE714EA8C8,
        GROUP_NAME,
        "count_rust_reset_s_key_s_47a724be714ea8c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47a724be714ea8c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47a724be714ea8c8)]
    fn rust_47a724be714ea8c8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47a724be714ea8c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47a724be714ea8c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47A724BE714EA8C8,
        GROUP_NAME,
        "count_rust_reset_s_key_s_47a724be714ea8c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47a724be714ea8c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47a724be714ea8c8)]
    fn reference_47a724be714ea8c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47a724be714ea8c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c138cba4e26df72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C138CBA4E26DF72,
        GROUP_NAME,
        "count_java_set_s_key_s_3c138cba4e26df72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c138cba4e26df72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c138cba4e26df72)]
    fn native_3c138cba4e26df72(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c138cba4e26df72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c138cba4e26df72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C138CBA4E26DF72,
        GROUP_NAME,
        "count_rust_set_s_key_s_3c138cba4e26df72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c138cba4e26df72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c138cba4e26df72)]
    fn rust_3c138cba4e26df72(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c138cba4e26df72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c138cba4e26df72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C138CBA4E26DF72,
        GROUP_NAME,
        "count_rust_set_s_key_s_3c138cba4e26df72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c138cba4e26df72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c138cba4e26df72)]
    fn reference_3c138cba4e26df72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c138cba4e26df72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1749d3041aa6cdf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1749D3041AA6CDF9, GROUP_NAME, "count_rust_l_1749d3041aa6cdf9")]
    #[bench::empty(args = (0usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1749d3041aa6cdf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1749d3041aa6cdf9)]
    fn rust_1749d3041aa6cdf9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1749d3041aa6cdf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1749d3041aa6cdf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1749D3041AA6CDF9,
        GROUP_NAME,
        "count_rust_l_1749d3041aa6cdf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1749d3041aa6cdf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1749d3041aa6cdf9)]
    fn reference_1749d3041aa6cdf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1749d3041aa6cdf9"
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
                criterion::BenchmarkId::new(NATIVE_4D0FD6388FF54D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d0fd6388ff54d23(regime);
                    bencher.iter(|| native_4d0fd6388ff54d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D0FD6388FF54D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d0fd6388ff54d23(regime);
                    bencher.iter(|| rust_4d0fd6388ff54d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D0FD6388FF54D23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d0fd6388ff54d23(regime);
                    bencher.iter(|| reference_4d0fd6388ff54d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56964D16AB640692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56964d16ab640692(regime);
                    bencher.iter(|| native_56964d16ab640692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56964D16AB640692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56964d16ab640692(regime);
                    bencher.iter(|| rust_56964d16ab640692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56964D16AB640692.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56964d16ab640692(regime);
                    bencher.iter(|| reference_56964d16ab640692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFF79476A972DA99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aff79476a972da99(regime);
                    bencher.iter(|| native_aff79476a972da99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFF79476A972DA99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aff79476a972da99(regime);
                    bencher.iter(|| rust_aff79476a972da99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFF79476A972DA99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aff79476a972da99(regime);
                    bencher.iter(|| reference_aff79476a972da99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_992B7D026DCCC509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_992b7d026dccc509(regime);
                    bencher.iter(|| native_992b7d026dccc509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_992B7D026DCCC509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_992b7d026dccc509(regime);
                    bencher.iter(|| rust_992b7d026dccc509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_992B7D026DCCC509.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_992b7d026dccc509(regime);
                    bencher.iter(|| reference_992b7d026dccc509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B615CAA06295125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b615caa06295125(regime);
                    bencher.iter(|| native_7b615caa06295125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B615CAA06295125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b615caa06295125(regime);
                    bencher.iter(|| rust_7b615caa06295125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B615CAA06295125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b615caa06295125(regime);
                    bencher.iter(|| reference_7b615caa06295125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75EA7CF074CA19C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75ea7cf074ca19c4(regime);
                    bencher.iter(|| native_75ea7cf074ca19c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75EA7CF074CA19C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75ea7cf074ca19c4(regime);
                    bencher.iter(|| rust_75ea7cf074ca19c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75EA7CF074CA19C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ea7cf074ca19c4(regime);
                    bencher.iter(|| reference_75ea7cf074ca19c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E148EF978F2EA1F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e148ef978f2ea1f6(regime);
                    bencher.iter(|| native_e148ef978f2ea1f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E148EF978F2EA1F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e148ef978f2ea1f6(regime);
                    bencher.iter(|| rust_e148ef978f2ea1f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E148EF978F2EA1F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e148ef978f2ea1f6(regime);
                    bencher.iter(|| reference_e148ef978f2ea1f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CDB8D056AC821A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cdb8d056ac821a2(regime);
                    bencher.iter(|| native_9cdb8d056ac821a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CDB8D056AC821A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cdb8d056ac821a2(regime);
                    bencher.iter(|| rust_9cdb8d056ac821a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CDB8D056AC821A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cdb8d056ac821a2(regime);
                    bencher.iter(|| reference_9cdb8d056ac821a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB1316094DD24A88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb1316094dd24a88(regime);
                    bencher.iter(|| native_bb1316094dd24a88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB1316094DD24A88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb1316094dd24a88(regime);
                    bencher.iter(|| rust_bb1316094dd24a88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB1316094DD24A88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb1316094dd24a88(regime);
                    bencher.iter(|| reference_bb1316094dd24a88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9F4A28404CBE273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9f4a28404cbe273(regime);
                    bencher.iter(|| native_f9f4a28404cbe273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9F4A28404CBE273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9f4a28404cbe273(regime);
                    bencher.iter(|| rust_f9f4a28404cbe273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9F4A28404CBE273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9f4a28404cbe273(regime);
                    bencher.iter(|| reference_f9f4a28404cbe273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1432BCED0E4EEB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1432bced0e4eeb7(regime);
                    bencher.iter(|| native_a1432bced0e4eeb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1432BCED0E4EEB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1432bced0e4eeb7(regime);
                    bencher.iter(|| rust_a1432bced0e4eeb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1432BCED0E4EEB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1432bced0e4eeb7(regime);
                    bencher.iter(|| reference_a1432bced0e4eeb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D165175B6DE86D1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d165175b6de86d1c(regime);
                    bencher.iter(|| native_d165175b6de86d1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D165175B6DE86D1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d165175b6de86d1c(regime);
                    bencher.iter(|| rust_d165175b6de86d1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D165175B6DE86D1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d165175b6de86d1c(regime);
                    bencher.iter(|| reference_d165175b6de86d1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFBEEDF474CB1338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffbeedf474cb1338(regime);
                    bencher.iter(|| native_ffbeedf474cb1338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFBEEDF474CB1338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffbeedf474cb1338(regime);
                    bencher.iter(|| rust_ffbeedf474cb1338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFBEEDF474CB1338.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffbeedf474cb1338(regime);
                    bencher.iter(|| reference_ffbeedf474cb1338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_298EE5D1504393CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_298ee5d1504393cd(regime);
                    bencher.iter(|| native_298ee5d1504393cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_298EE5D1504393CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_298ee5d1504393cd(regime);
                    bencher.iter(|| rust_298ee5d1504393cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_298EE5D1504393CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_298ee5d1504393cd(regime);
                    bencher.iter(|| reference_298ee5d1504393cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EE0A9A6390F0A03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ee0a9a6390f0a03(regime);
                    bencher.iter(|| native_6ee0a9a6390f0a03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EE0A9A6390F0A03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ee0a9a6390f0a03(regime);
                    bencher.iter(|| rust_6ee0a9a6390f0a03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EE0A9A6390F0A03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ee0a9a6390f0a03(regime);
                    bencher.iter(|| reference_6ee0a9a6390f0a03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1895D06E7100CA60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1895d06e7100ca60(regime);
                    bencher.iter(|| native_1895d06e7100ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1895D06E7100CA60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1895d06e7100ca60(regime);
                    bencher.iter(|| rust_1895d06e7100ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1895D06E7100CA60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1895d06e7100ca60(regime);
                    bencher.iter(|| reference_1895d06e7100ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55B7C56E9D841D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55b7c56e9d841d0c(regime);
                    bencher.iter(|| native_55b7c56e9d841d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55B7C56E9D841D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55b7c56e9d841d0c(regime);
                    bencher.iter(|| rust_55b7c56e9d841d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55B7C56E9D841D0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55b7c56e9d841d0c(regime);
                    bencher.iter(|| reference_55b7c56e9d841d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DBBD51B993FF521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dbbd51b993ff521(regime);
                    bencher.iter(|| native_5dbbd51b993ff521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DBBD51B993FF521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dbbd51b993ff521(regime);
                    bencher.iter(|| rust_5dbbd51b993ff521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DBBD51B993FF521.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dbbd51b993ff521(regime);
                    bencher.iter(|| reference_5dbbd51b993ff521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_480E4379C7B280AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_480e4379c7b280aa(regime);
                    bencher.iter(|| native_480e4379c7b280aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_480E4379C7B280AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_480e4379c7b280aa(regime);
                    bencher.iter(|| rust_480e4379c7b280aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_480E4379C7B280AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_480e4379c7b280aa(regime);
                    bencher.iter(|| reference_480e4379c7b280aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF9668332B718C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf9668332b718c89(regime);
                    bencher.iter(|| native_cf9668332b718c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF9668332B718C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf9668332b718c89(regime);
                    bencher.iter(|| rust_cf9668332b718c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF9668332B718C89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf9668332b718c89(regime);
                    bencher.iter(|| reference_cf9668332b718c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7876124988C73E1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7876124988c73e1e(regime);
                    bencher.iter(|| native_7876124988c73e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7876124988C73E1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7876124988c73e1e(regime);
                    bencher.iter(|| rust_7876124988c73e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7876124988C73E1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7876124988c73e1e(regime);
                    bencher.iter(|| reference_7876124988c73e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_764AA8D1DF3CD640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_764aa8d1df3cd640(regime);
                    bencher.iter(|| native_764aa8d1df3cd640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_764AA8D1DF3CD640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_764aa8d1df3cd640(regime);
                    bencher.iter(|| rust_764aa8d1df3cd640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_764AA8D1DF3CD640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_764aa8d1df3cd640(regime);
                    bencher.iter(|| reference_764aa8d1df3cd640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D19CB49BA610F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d19cb49ba610f58(regime);
                    bencher.iter(|| rust_6d19cb49ba610f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D19CB49BA610F58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d19cb49ba610f58(regime);
                    bencher.iter(|| reference_6d19cb49ba610f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87B48AB09CBDF9A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87b48ab09cbdf9a7(regime);
                    bencher.iter(|| native_87b48ab09cbdf9a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87B48AB09CBDF9A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87b48ab09cbdf9a7(regime);
                    bencher.iter(|| rust_87b48ab09cbdf9a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87B48AB09CBDF9A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87b48ab09cbdf9a7(regime);
                    bencher.iter(|| reference_87b48ab09cbdf9a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5E15362283F760F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5e15362283f760f(regime);
                    bencher.iter(|| native_f5e15362283f760f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5E15362283F760F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5e15362283f760f(regime);
                    bencher.iter(|| rust_f5e15362283f760f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5E15362283F760F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5e15362283f760f(regime);
                    bencher.iter(|| reference_f5e15362283f760f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_015DD9B8CFA8144E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_015dd9b8cfa8144e(regime);
                    bencher.iter(|| native_015dd9b8cfa8144e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_015DD9B8CFA8144E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_015dd9b8cfa8144e(regime);
                    bencher.iter(|| rust_015dd9b8cfa8144e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_015DD9B8CFA8144E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_015dd9b8cfa8144e(regime);
                    bencher.iter(|| reference_015dd9b8cfa8144e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_616E942537B78ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_616e942537b78acb(regime);
                    bencher.iter(|| native_616e942537b78acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_616E942537B78ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_616e942537b78acb(regime);
                    bencher.iter(|| rust_616e942537b78acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_616E942537B78ACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_616e942537b78acb(regime);
                    bencher.iter(|| reference_616e942537b78acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AC89039ABBA58B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ac89039abba58b0(regime);
                    bencher.iter(|| native_8ac89039abba58b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AC89039ABBA58B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ac89039abba58b0(regime);
                    bencher.iter(|| rust_8ac89039abba58b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AC89039ABBA58B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ac89039abba58b0(regime);
                    bencher.iter(|| reference_8ac89039abba58b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB3AA3F31EE97801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb3aa3f31ee97801(regime);
                    bencher.iter(|| native_cb3aa3f31ee97801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB3AA3F31EE97801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb3aa3f31ee97801(regime);
                    bencher.iter(|| rust_cb3aa3f31ee97801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB3AA3F31EE97801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb3aa3f31ee97801(regime);
                    bencher.iter(|| reference_cb3aa3f31ee97801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47A724BE714EA8C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47a724be714ea8c8(regime);
                    bencher.iter(|| native_47a724be714ea8c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47A724BE714EA8C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47a724be714ea8c8(regime);
                    bencher.iter(|| rust_47a724be714ea8c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47A724BE714EA8C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47a724be714ea8c8(regime);
                    bencher.iter(|| reference_47a724be714ea8c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C138CBA4E26DF72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c138cba4e26df72(regime);
                    bencher.iter(|| native_3c138cba4e26df72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C138CBA4E26DF72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c138cba4e26df72(regime);
                    bencher.iter(|| rust_3c138cba4e26df72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C138CBA4E26DF72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c138cba4e26df72(regime);
                    bencher.iter(|| reference_3c138cba4e26df72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1749D3041AA6CDF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1749d3041aa6cdf9(regime);
                    bencher.iter(|| rust_1749d3041aa6cdf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1749D3041AA6CDF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1749d3041aa6cdf9(regime);
                    bencher.iter(|| reference_1749d3041aa6cdf9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4D0FD6388FF54D23 , RUST_4D0FD6388FF54D23 , REFERENCE_4D0FD6388FF54D23 , NATIVE_56964D16AB640692 , RUST_56964D16AB640692 , REFERENCE_56964D16AB640692 , NATIVE_AFF79476A972DA99 , RUST_AFF79476A972DA99 , REFERENCE_AFF79476A972DA99 , NATIVE_992B7D026DCCC509 , RUST_992B7D026DCCC509 , REFERENCE_992B7D026DCCC509 , NATIVE_7B615CAA06295125 , RUST_7B615CAA06295125 , REFERENCE_7B615CAA06295125 , NATIVE_75EA7CF074CA19C4 , RUST_75EA7CF074CA19C4 , REFERENCE_75EA7CF074CA19C4 , NATIVE_E148EF978F2EA1F6 , RUST_E148EF978F2EA1F6 , REFERENCE_E148EF978F2EA1F6 , NATIVE_9CDB8D056AC821A2 , RUST_9CDB8D056AC821A2 , REFERENCE_9CDB8D056AC821A2 , NATIVE_BB1316094DD24A88 , RUST_BB1316094DD24A88 , REFERENCE_BB1316094DD24A88 , NATIVE_F9F4A28404CBE273 , RUST_F9F4A28404CBE273 , REFERENCE_F9F4A28404CBE273 , NATIVE_A1432BCED0E4EEB7 , RUST_A1432BCED0E4EEB7 , REFERENCE_A1432BCED0E4EEB7 , NATIVE_D165175B6DE86D1C , RUST_D165175B6DE86D1C , REFERENCE_D165175B6DE86D1C , NATIVE_FFBEEDF474CB1338 , RUST_FFBEEDF474CB1338 , REFERENCE_FFBEEDF474CB1338 , NATIVE_298EE5D1504393CD , RUST_298EE5D1504393CD , REFERENCE_298EE5D1504393CD , NATIVE_6EE0A9A6390F0A03 , RUST_6EE0A9A6390F0A03 , REFERENCE_6EE0A9A6390F0A03 , NATIVE_1895D06E7100CA60 , RUST_1895D06E7100CA60 , REFERENCE_1895D06E7100CA60 , NATIVE_55B7C56E9D841D0C , RUST_55B7C56E9D841D0C , REFERENCE_55B7C56E9D841D0C , NATIVE_5DBBD51B993FF521 , RUST_5DBBD51B993FF521 , REFERENCE_5DBBD51B993FF521 , NATIVE_480E4379C7B280AA , RUST_480E4379C7B280AA , REFERENCE_480E4379C7B280AA , NATIVE_CF9668332B718C89 , RUST_CF9668332B718C89 , REFERENCE_CF9668332B718C89 , NATIVE_7876124988C73E1E , RUST_7876124988C73E1E , REFERENCE_7876124988C73E1E , NATIVE_764AA8D1DF3CD640 , RUST_764AA8D1DF3CD640 , REFERENCE_764AA8D1DF3CD640 , RUST_6D19CB49BA610F58 , REFERENCE_6D19CB49BA610F58 , NATIVE_87B48AB09CBDF9A7 , RUST_87B48AB09CBDF9A7 , REFERENCE_87B48AB09CBDF9A7 , NATIVE_F5E15362283F760F , RUST_F5E15362283F760F , REFERENCE_F5E15362283F760F , NATIVE_015DD9B8CFA8144E , RUST_015DD9B8CFA8144E , REFERENCE_015DD9B8CFA8144E , NATIVE_616E942537B78ACB , RUST_616E942537B78ACB , REFERENCE_616E942537B78ACB , NATIVE_8AC89039ABBA58B0 , RUST_8AC89039ABBA58B0 , REFERENCE_8AC89039ABBA58B0 , NATIVE_CB3AA3F31EE97801 , RUST_CB3AA3F31EE97801 , REFERENCE_CB3AA3F31EE97801 , NATIVE_47A724BE714EA8C8 , RUST_47A724BE714EA8C8 , REFERENCE_47A724BE714EA8C8 , NATIVE_3C138CBA4E26DF72 , RUST_3C138CBA4E26DF72 , REFERENCE_3C138CBA4E26DF72 , RUST_1749D3041AA6CDF9 , REFERENCE_1749D3041AA6CDF9] , } , } ,);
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
