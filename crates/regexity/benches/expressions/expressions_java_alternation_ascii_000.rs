//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_ascii_000";
regexity::regex!(Native0, "(whitelist|blacklist)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(whitelist|blacklist)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(0|false|no)", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(0|false|no)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(1|true|yes)", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(1|true|yes)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(Submit Application Request|AM Allocated Container|AM Released Container|finalState=FAILED|ApplicationSummary|, Resource:)",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(Submit Application Request|AM Allocated Container|AM Released Container|finalState=FAILED|ApplicationSummary|, Resource:)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "-?(maven|plugin)-?", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "-?(maven|plugin)-?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\\\([\"\\\\/bfnrt]|u[0-9a-fA-F]{4})",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\\\([\"\\\\/bfnrt]|u[0-9a-fA-F]{4})",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\$([A-Za-z0-9_]+|\\{[A-Za-z0-9_.]+\\}|\\$)",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\$([A-Za-z0-9_]+|\\{[A-Za-z0-9_.]+\\}|\\$)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, " (NAME|ID)=", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, " (NAME|ID)=", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "any(Boolean|Byte|Char|Double|Float|Int|Long|Short)?",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "any(Boolean|Byte|Char|Double|Float|Int|Long|Short)?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "falls?[ -]?thr(u|ough)", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "falls?[ -]?thr(u|ough)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "</(?:script|pre|style|textarea)>", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "</(?:script|pre|style|textarea)>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?i)(?:row|col)(?:group)?", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?i)(?:row|col)(?:group)?", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "/(images|jsbundles|css|scripts|adjuncts)/|/favicon[.](ico|svg)|/ajax",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "/(images|jsbundles|css|scripts|adjuncts)/|/favicon[.](ico|svg)|/ajax",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)%0[0-9A-F]|(?i)%1[0-9A-F]|(?i)%7F",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)%0[0-9A-F]|(?i)%1[0-9A-F]|(?i)%7F",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\n|(\r\n)|\r", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\n|(\r\n)|\r", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "0|[0-9]+[mu]?s", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "0|[0-9]+[mu]?s", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "uniform|exp(onential)?[(](?<exp>[0-9.]+)[)]|q(uantized)?exp(onential)?[(](?<qexp>[0-9.]+)[)]",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "uniform|exp(onential)?[(](?<exp>[0-9.]+)[)]|q(uantized)?exp(onential)?[(](?<qexp>[0-9.]+)[)]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\\\u0000|\\\\u0009|\\\\u000[bB]|\\\\u000[cC]|\\\\u0020|\\\\u007[fF]|\\\\u0085|\\\\u009[fF]|\\\\u00[aA]0|\\\\u00[aA][dD]|\\\\u04[fF]9|\\\\u05[bB][eE]|\\\\u05[dD]0|\\\\u05[eE][aA]|\\\\u05[fF]3|\\\\u05[fF]4|\\\\u0600|\\\\u0604|\\\\u061[cC]|\\\\u06[dD]{2}|\\\\u06[fF]{2}|\\\\u070[fF]|\\\\u0750|\\\\u077[fF]|\\\\u0[eE]00|\\\\u0[eE]7[fF]|\\\\u1680|\\\\u180[eE]|\\\\u1[eE]00|\\\\u2000|\\\\u2001|\\\\u2002|\\\\u2003|\\\\u2004|\\\\u2005|\\\\u2006|\\\\u2007|\\\\u2008|\\\\u2009|\\\\u200[aA]|\\\\u200[fF]|\\\\u2025|\\\\u2028|\\\\u2029|\\\\u202[fF]|\\\\u205[fF]|\\\\u2064|\\\\u2066|\\\\u2067|\\\\u2068|\\\\u2069|\\\\u206[aA]|\\\\u206[fF]|\\\\u20[aA][fF]|\\\\u2100|\\\\u213[aA]|\\\\u3000|\\\\u[dD]800|\\\\u[fF]8[fF]{2}|\\\\u[fF][bB]50|\\\\u[fF][dD][fF]{2}|\\\\u[fF][eE]70|\\\\u[fF][eE][fF]{2}|\\\\u[fF]{2}0[eE]|\\\\u[fF]{2}61|\\\\u[fF]{2}[dD][cC]|\\\\u[fF]{3}9|\\\\u[fF]{3}[aA]|\\\\u[fF]{3}[bB]|\\\\u[fF]{4}",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\\\u0000|\\\\u0009|\\\\u000[bB]|\\\\u000[cC]|\\\\u0020|\\\\u007[fF]|\\\\u0085|\\\\u009[fF]|\\\\u00[aA]0|\\\\u00[aA][dD]|\\\\u04[fF]9|\\\\u05[bB][eE]|\\\\u05[dD]0|\\\\u05[eE][aA]|\\\\u05[fF]3|\\\\u05[fF]4|\\\\u0600|\\\\u0604|\\\\u061[cC]|\\\\u06[dD]{2}|\\\\u06[fF]{2}|\\\\u070[fF]|\\\\u0750|\\\\u077[fF]|\\\\u0[eE]00|\\\\u0[eE]7[fF]|\\\\u1680|\\\\u180[eE]|\\\\u1[eE]00|\\\\u2000|\\\\u2001|\\\\u2002|\\\\u2003|\\\\u2004|\\\\u2005|\\\\u2006|\\\\u2007|\\\\u2008|\\\\u2009|\\\\u200[aA]|\\\\u200[fF]|\\\\u2025|\\\\u2028|\\\\u2029|\\\\u202[fF]|\\\\u205[fF]|\\\\u2064|\\\\u2066|\\\\u2067|\\\\u2068|\\\\u2069|\\\\u206[aA]|\\\\u206[fF]|\\\\u20[aA][fF]|\\\\u2100|\\\\u213[aA]|\\\\u3000|\\\\u[dD]800|\\\\u[fF]8[fF]{2}|\\\\u[fF][bB]50|\\\\u[fF][dD][fF]{2}|\\\\u[fF][eE]70|\\\\u[fF][eE][fF]{2}|\\\\u[fF]{2}0[eE]|\\\\u[fF]{2}61|\\\\u[fF]{2}[dD][cC]|\\\\u[fF]{3}9|\\\\u[fF]{3}[aA]|\\\\u[fF]{3}[bB]|\\\\u[fF]{4}",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\r\n|\r|\n", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\r\n|\r|\n", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\r\\n|\\n|\\r", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\r\\n|\\n|\\r", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "basic|moderate|modern|comprehensive",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "basic|moderate|modern|comprehensive",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "africa|antarctica|asia|australasia|backward|etcetera|europe|northamerica|southamerica",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "africa|antarctica|asia|australasia|backward|etcetera|europe|northamerica|southamerica",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?:aqua|black|blue|fuchsia|gray|grey|green|lime|maroon|navy|olive|purple|red|silver|teal|white|yellow)",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?:aqua|black|blue|fuchsia|gray|grey|green|lime|maroon|navy|olive|purple|red|silver|teal|white|yellow)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
static ENTRIES: [support::Entry; 24usize] = [
    support::Entry {
        local: 0usize,
        index: 3243usize,
        id: "6c1518d1054705da",
        pattern: "(whitelist|blacklist)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 750usize,
        id: "11f9b70bf9f2a288",
        pattern: "(0|false|no)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/statements/PropertyDefinitions.java",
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
        index: 754usize,
        id: "76db32033dae5820",
        pattern: "(1|true|yes)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/statements/PropertyDefinitions.java",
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
        index: 2170usize,
        id: "0275afc80f957700",
        pattern: "(Submit Application Request|AM Allocated Container|AM Released Container|finalState=FAILED|ApplicationSummary|, Resource:)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 5422usize,
        id: "e9e38e997159aed9",
        pattern: "[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/yaml/backend/src/schema/YamlGenericValueAdapter.java",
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
        index: 3351usize,
        id: "8b77830d9ed5a1f8",
        pattern: "-?(maven|plugin)-?",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-plugin-api/src/main/java/org/apache/maven/plugin/descriptor/PluginDescriptor.java",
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
        index: 7476usize,
        id: "2360baed7bf0cf60",
        pattern: "\\\\([\"\\\\/bfnrt]|u[0-9a-fA-F]{4})",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/json/src/com/intellij/json/codeinsight/StandardJsonLiteralChecker.java",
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
        index: 6254usize,
        id: "1b9d6a333b70d920",
        pattern: "\\$([A-Za-z0-9_]+|\\{[A-Za-z0-9_.]+\\}|\\$)",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/Util.java",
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
        index: 119usize,
        id: "cb033d4564f93e79",
        pattern: " (NAME|ID)=",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/lang-impl/src/com/intellij/codeInsight/documentation/AbstractExternalFilter.java",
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
        index: 13064usize,
        id: "2800a29edd691b51",
        pattern: "any(Boolean|Byte|Char|Double|Float|Int|Long|Short)?",
        engine: "Java Pattern",
        url: "https://github.com/mockito/mockito/blob/5a676bcd9ef9a10db46e1dc34e190eb46faa2687/mockito-extensions/mockito-errorprone/src/main/java/org/mockito/errorprone/bugpatterns/MockitoAnyIncorrectPrimitiveType.java",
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
        index: 13267usize,
        id: "7a12fc63c1e32e6f",
        pattern: "falls?[ -]?thr(u|ough)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/coding/FallThroughCheck.java",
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
        index: 4275usize,
        id: "5c7fa79e409a4aa7",
        pattern: "</(?:script|pre|style|textarea)>",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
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
        index: 1450usize,
        id: "812db0bc9969ed06",
        pattern: "(?i)(?:row|col)(?:group)?",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 3583usize,
        id: "bc3131f75df2117f",
        pattern: "/(images|jsbundles|css|scripts|adjuncts)/|/favicon[.](ico|svg)|/ajax",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/security/ChainedServletFilter.java",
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
        index: 1427usize,
        id: "cc84f1da0136cba3",
        pattern: "(?i)%0[0-9A-F]|(?i)%1[0-9A-F]|(?i)%7F",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi/src/main/java/org/keycloak/utils/StringUtil.java",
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
        index: 77usize,
        id: "913d6b3c979b2a96",
        pattern: "\n|(\r\n)|\r",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.javadoc/share/classes/jdk/javadoc/internal/doclets/formats/html/taglets/snippet/Parser.java",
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
        index: 3692usize,
        id: "8971ff2e7e595d4c",
        pattern: "0|[0-9]+[mu]?s",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/TimeoutStrategy.java",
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
        index: 13839usize,
        id: "e69b81f1df1e0cdf",
        pattern: "uniform|exp(onential)?[(](?<exp>[0-9.]+)[)]|q(uantized)?exp(onential)?[(](?<qexp>[0-9.]+)[)]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/RetryStrategy.java",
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
        index: 7543usize,
        id: "6e8b227c01726613",
        pattern: "\\\\u0000|\\\\u0009|\\\\u000[bB]|\\\\u000[cC]|\\\\u0020|\\\\u007[fF]|\\\\u0085|\\\\u009[fF]|\\\\u00[aA]0|\\\\u00[aA][dD]|\\\\u04[fF]9|\\\\u05[bB][eE]|\\\\u05[dD]0|\\\\u05[eE][aA]|\\\\u05[fF]3|\\\\u05[fF]4|\\\\u0600|\\\\u0604|\\\\u061[cC]|\\\\u06[dD]{2}|\\\\u06[fF]{2}|\\\\u070[fF]|\\\\u0750|\\\\u077[fF]|\\\\u0[eE]00|\\\\u0[eE]7[fF]|\\\\u1680|\\\\u180[eE]|\\\\u1[eE]00|\\\\u2000|\\\\u2001|\\\\u2002|\\\\u2003|\\\\u2004|\\\\u2005|\\\\u2006|\\\\u2007|\\\\u2008|\\\\u2009|\\\\u200[aA]|\\\\u200[fF]|\\\\u2025|\\\\u2028|\\\\u2029|\\\\u202[fF]|\\\\u205[fF]|\\\\u2064|\\\\u2066|\\\\u2067|\\\\u2068|\\\\u2069|\\\\u206[aA]|\\\\u206[fF]|\\\\u20[aA][fF]|\\\\u2100|\\\\u213[aA]|\\\\u3000|\\\\u[dD]800|\\\\u[fF]8[fF]{2}|\\\\u[fF][bB]50|\\\\u[fF][dD][fF]{2}|\\\\u[fF][eE]70|\\\\u[fF][eE][fF]{2}|\\\\u[fF]{2}0[eE]|\\\\u[fF]{2}61|\\\\u[fF]{2}[dD][cC]|\\\\u[fF]{3}9|\\\\u[fF]{3}[aA]|\\\\u[fF]{3}[bB]|\\\\u[fF]{4}",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/AvoidEscapedUnicodeCharactersCheck.java",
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
        index: 78usize,
        id: "42717c3a8a50099f",
        pattern: "\r\n|\r|\n",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-shared/ktor-sse/common/src/io/ktor/sse/ServerSentEvent.kt",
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
        index: 8144usize,
        id: "8adfe57cc69f111d",
        pattern: "\\r\\n|\\n|\\r",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/ssl/Utilities.java",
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
        index: 13100usize,
        id: "e9984f88763b1da5",
        pattern: "basic|moderate|modern|comprehensive",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 13053usize,
        id: "0370a2f11ac2e5d3",
        pattern: "africa|antarctica|asia|australasia|backward|etcetera|europe|northamerica|southamerica",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 1082usize,
        id: "30594bc004e2902f",
        pattern: "(?:aqua|black|blue|fuchsia|gray|grey|green|lime|maroon|navy|olive|purple|red|silver|teal|white|yellow)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
];
mod measurements {
    use super::*;
    fn setup_rust_6c1518d1054705da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C1518D1054705DA,
        GROUP_NAME,
        "count_rust_whitelist_blacklist_6c1518d1054705da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c1518d1054705da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c1518d1054705da)]
    fn rust_6c1518d1054705da(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c1518d1054705da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c1518d1054705da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C1518D1054705DA,
        GROUP_NAME,
        "count_rust_whitelist_blacklist_6c1518d1054705da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c1518d1054705da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c1518d1054705da)]
    fn reference_6c1518d1054705da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c1518d1054705da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11f9b70bf9f2a288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11F9B70BF9F2A288,
        GROUP_NAME,
        "count_rust_0_false_no_11f9b70bf9f2a288"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11f9b70bf9f2a288)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11f9b70bf9f2a288)]
    fn rust_11f9b70bf9f2a288(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11f9b70bf9f2a288"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11f9b70bf9f2a288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11F9B70BF9F2A288,
        GROUP_NAME,
        "count_rust_0_false_no_11f9b70bf9f2a288"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11f9b70bf9f2a288)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11f9b70bf9f2a288)]
    fn reference_11f9b70bf9f2a288(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11f9b70bf9f2a288"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76db32033dae5820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76DB32033DAE5820,
        GROUP_NAME,
        "count_rust_1_true_yes_76db32033dae5820"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76db32033dae5820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76db32033dae5820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76db32033dae5820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76db32033dae5820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76db32033dae5820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76db32033dae5820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76db32033dae5820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76db32033dae5820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76db32033dae5820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76db32033dae5820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76db32033dae5820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76db32033dae5820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76db32033dae5820)]
    fn rust_76db32033dae5820(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76db32033dae5820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76db32033dae5820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76DB32033DAE5820,
        GROUP_NAME,
        "count_rust_1_true_yes_76db32033dae5820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76db32033dae5820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76db32033dae5820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76db32033dae5820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76db32033dae5820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76db32033dae5820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76db32033dae5820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76db32033dae5820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76db32033dae5820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76db32033dae5820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76db32033dae5820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76db32033dae5820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76db32033dae5820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76db32033dae5820)]
    fn reference_76db32033dae5820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76db32033dae5820"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0275afc80f957700(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0275AFC80F957700,
        GROUP_NAME,
        "count_rust_submit_application_request_a_0275afc80f957700"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0275afc80f957700)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0275afc80f957700)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0275afc80f957700)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0275afc80f957700)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0275afc80f957700)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0275afc80f957700)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0275afc80f957700)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0275afc80f957700)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0275afc80f957700)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0275afc80f957700)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0275afc80f957700)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0275afc80f957700)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0275afc80f957700)]
    fn rust_0275afc80f957700(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0275afc80f957700"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0275afc80f957700(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0275AFC80F957700,
        GROUP_NAME,
        "count_rust_submit_application_request_a_0275afc80f957700"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0275afc80f957700)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0275afc80f957700)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0275afc80f957700)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0275afc80f957700)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0275afc80f957700)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0275afc80f957700)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0275afc80f957700)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0275afc80f957700)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0275afc80f957700)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0275afc80f957700)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0275afc80f957700)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0275afc80f957700)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0275afc80f957700)]
    fn reference_0275afc80f957700(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0275afc80f957700"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9e38e997159aed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9E38E997159AED9,
        GROUP_NAME,
        "count_rust_0_bb_0_1_e9e38e997159aed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9e38e997159aed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9e38e997159aed9)]
    fn rust_e9e38e997159aed9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9e38e997159aed9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9e38e997159aed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9E38E997159AED9,
        GROUP_NAME,
        "count_rust_0_bb_0_1_e9e38e997159aed9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9e38e997159aed9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9e38e997159aed9)]
    fn reference_e9e38e997159aed9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9e38e997159aed9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b77830d9ed5a1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B77830D9ED5A1F8,
        GROUP_NAME,
        "count_rust_maven_plugin_8b77830d9ed5a1f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b77830d9ed5a1f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b77830d9ed5a1f8)]
    fn rust_8b77830d9ed5a1f8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b77830d9ed5a1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b77830d9ed5a1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B77830D9ED5A1F8,
        GROUP_NAME,
        "count_rust_maven_plugin_8b77830d9ed5a1f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b77830d9ed5a1f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b77830d9ed5a1f8)]
    fn reference_8b77830d9ed5a1f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b77830d9ed5a1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2360baed7bf0cf60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2360BAED7BF0CF60,
        GROUP_NAME,
        "count_rust_bfnrt_u_0_9a_2360baed7bf0cf60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2360baed7bf0cf60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2360baed7bf0cf60)]
    fn rust_2360baed7bf0cf60(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2360baed7bf0cf60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2360baed7bf0cf60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2360BAED7BF0CF60,
        GROUP_NAME,
        "count_rust_bfnrt_u_0_9a_2360baed7bf0cf60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2360baed7bf0cf60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2360baed7bf0cf60)]
    fn reference_2360baed7bf0cf60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2360baed7bf0cf60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b9d6a333b70d920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B9D6A333B70D920,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b9d6a333b70d920"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b9d6a333b70d920)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b9d6a333b70d920)]
    fn rust_1b9d6a333b70d920(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b9d6a333b70d920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b9d6a333b70d920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B9D6A333B70D920,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b9d6a333b70d920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b9d6a333b70d920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b9d6a333b70d920)]
    fn reference_1b9d6a333b70d920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b9d6a333b70d920"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb033d4564f93e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB033D4564F93E79,
        GROUP_NAME,
        "count_rust_name_id_cb033d4564f93e79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb033d4564f93e79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb033d4564f93e79)]
    fn rust_cb033d4564f93e79(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb033d4564f93e79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb033d4564f93e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB033D4564F93E79,
        GROUP_NAME,
        "count_rust_name_id_cb033d4564f93e79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb033d4564f93e79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb033d4564f93e79)]
    fn reference_cb033d4564f93e79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb033d4564f93e79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2800a29edd691b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2800A29EDD691B51,
        GROUP_NAME,
        "count_rust_any_boolean_byte_char_2800a29edd691b51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2800a29edd691b51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2800a29edd691b51)]
    fn rust_2800a29edd691b51(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2800a29edd691b51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2800a29edd691b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2800A29EDD691B51,
        GROUP_NAME,
        "count_rust_any_boolean_byte_char_2800a29edd691b51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2800a29edd691b51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2800a29edd691b51)]
    fn reference_2800a29edd691b51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2800a29edd691b51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a12fc63c1e32e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A12FC63C1E32E6F,
        GROUP_NAME,
        "count_rust_falls_thr_u_ough_7a12fc63c1e32e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a12fc63c1e32e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a12fc63c1e32e6f)]
    fn rust_7a12fc63c1e32e6f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a12fc63c1e32e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a12fc63c1e32e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A12FC63C1E32E6F,
        GROUP_NAME,
        "count_rust_falls_thr_u_ough_7a12fc63c1e32e6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a12fc63c1e32e6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a12fc63c1e32e6f)]
    fn reference_7a12fc63c1e32e6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a12fc63c1e32e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c7fa79e409a4aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C7FA79E409A4AA7,
        GROUP_NAME,
        "count_rust_script_pre_style_textarea_5c7fa79e409a4aa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c7fa79e409a4aa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c7fa79e409a4aa7)]
    fn rust_5c7fa79e409a4aa7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c7fa79e409a4aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c7fa79e409a4aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C7FA79E409A4AA7,
        GROUP_NAME,
        "count_rust_script_pre_style_textarea_5c7fa79e409a4aa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c7fa79e409a4aa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c7fa79e409a4aa7)]
    fn reference_5c7fa79e409a4aa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c7fa79e409a4aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_812db0bc9969ed06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_812DB0BC9969ED06,
        GROUP_NAME,
        "count_rust_i_row_col_group_812db0bc9969ed06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_812db0bc9969ed06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_812db0bc9969ed06)]
    fn rust_812db0bc9969ed06(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_812db0bc9969ed06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_812db0bc9969ed06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_812DB0BC9969ED06,
        GROUP_NAME,
        "count_rust_i_row_col_group_812db0bc9969ed06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_812db0bc9969ed06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_812db0bc9969ed06)]
    fn reference_812db0bc9969ed06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_812db0bc9969ed06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3131f75df2117f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC3131F75DF2117F,
        GROUP_NAME,
        "count_rust_images_jsbundles_css_scripts_bc3131f75df2117f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3131f75df2117f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3131f75df2117f)]
    fn rust_bc3131f75df2117f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3131f75df2117f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3131f75df2117f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3131F75DF2117F,
        GROUP_NAME,
        "count_rust_images_jsbundles_css_scripts_bc3131f75df2117f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3131f75df2117f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3131f75df2117f)]
    fn reference_bc3131f75df2117f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3131f75df2117f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc84f1da0136cba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC84F1DA0136CBA3,
        GROUP_NAME,
        "count_rust_i_0_0_9a_cc84f1da0136cba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc84f1da0136cba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc84f1da0136cba3)]
    fn rust_cc84f1da0136cba3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc84f1da0136cba3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc84f1da0136cba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC84F1DA0136CBA3,
        GROUP_NAME,
        "count_rust_i_0_0_9a_cc84f1da0136cba3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc84f1da0136cba3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc84f1da0136cba3)]
    fn reference_cc84f1da0136cba3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc84f1da0136cba3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_913d6b3c979b2a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_913D6B3C979B2A96,
        GROUP_NAME,
        "count_rust_pattern_913d6b3c979b2a96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_913d6b3c979b2a96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_913d6b3c979b2a96)]
    fn rust_913d6b3c979b2a96(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_913d6b3c979b2a96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_913d6b3c979b2a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_913D6B3C979B2A96,
        GROUP_NAME,
        "count_rust_pattern_913d6b3c979b2a96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_913d6b3c979b2a96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_913d6b3c979b2a96)]
    fn reference_913d6b3c979b2a96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_913d6b3c979b2a96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8971ff2e7e595d4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8971FF2E7E595D4C,
        GROUP_NAME,
        "count_rust_0_0_9_mu_8971ff2e7e595d4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8971ff2e7e595d4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8971ff2e7e595d4c)]
    fn rust_8971ff2e7e595d4c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8971ff2e7e595d4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8971ff2e7e595d4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8971FF2E7E595D4C,
        GROUP_NAME,
        "count_rust_0_0_9_mu_8971ff2e7e595d4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8971ff2e7e595d4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8971ff2e7e595d4c)]
    fn reference_8971ff2e7e595d4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8971ff2e7e595d4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e69b81f1df1e0cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E69B81F1DF1E0CDF,
        GROUP_NAME,
        "count_rust_uniform_exp_onential_exp_e69b81f1df1e0cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e69b81f1df1e0cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e69b81f1df1e0cdf)]
    fn rust_e69b81f1df1e0cdf(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e69b81f1df1e0cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e69b81f1df1e0cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E69B81F1DF1E0CDF,
        GROUP_NAME,
        "count_rust_uniform_exp_onential_exp_e69b81f1df1e0cdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e69b81f1df1e0cdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e69b81f1df1e0cdf)]
    fn reference_e69b81f1df1e0cdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e69b81f1df1e0cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e8b227c01726613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E8B227C01726613,
        GROUP_NAME,
        "count_rust_u0000_u0009_u000_bb_6e8b227c01726613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e8b227c01726613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e8b227c01726613)]
    fn rust_6e8b227c01726613(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e8b227c01726613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e8b227c01726613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E8B227C01726613,
        GROUP_NAME,
        "count_rust_u0000_u0009_u000_bb_6e8b227c01726613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e8b227c01726613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e8b227c01726613)]
    fn reference_6e8b227c01726613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e8b227c01726613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42717c3a8a50099f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42717C3A8A50099F,
        GROUP_NAME,
        "count_rust_pattern_42717c3a8a50099f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42717c3a8a50099f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42717c3a8a50099f)]
    fn rust_42717c3a8a50099f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42717c3a8a50099f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42717c3a8a50099f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42717C3A8A50099F,
        GROUP_NAME,
        "count_rust_pattern_42717c3a8a50099f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42717c3a8a50099f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42717c3a8a50099f)]
    fn reference_42717c3a8a50099f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42717c3a8a50099f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8adfe57cc69f111d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ADFE57CC69F111D,
        GROUP_NAME,
        "count_rust_r_n_n_r_8adfe57cc69f111d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8adfe57cc69f111d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8adfe57cc69f111d)]
    fn rust_8adfe57cc69f111d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8adfe57cc69f111d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8adfe57cc69f111d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ADFE57CC69F111D,
        GROUP_NAME,
        "count_rust_r_n_n_r_8adfe57cc69f111d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8adfe57cc69f111d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8adfe57cc69f111d)]
    fn reference_8adfe57cc69f111d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8adfe57cc69f111d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9984f88763b1da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9984F88763B1DA5,
        GROUP_NAME,
        "count_rust_basic_moderate_modern_compre_e9984f88763b1da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9984f88763b1da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9984f88763b1da5)]
    fn rust_e9984f88763b1da5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9984f88763b1da5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9984f88763b1da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9984F88763B1DA5,
        GROUP_NAME,
        "count_rust_basic_moderate_modern_compre_e9984f88763b1da5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9984f88763b1da5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9984f88763b1da5)]
    fn reference_e9984f88763b1da5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9984f88763b1da5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0370a2f11ac2e5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0370A2F11AC2E5D3,
        GROUP_NAME,
        "count_rust_africa_antarctica_asia_austr_0370a2f11ac2e5d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0370a2f11ac2e5d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0370a2f11ac2e5d3)]
    fn rust_0370a2f11ac2e5d3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0370a2f11ac2e5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0370a2f11ac2e5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0370A2F11AC2E5D3,
        GROUP_NAME,
        "count_rust_africa_antarctica_asia_austr_0370a2f11ac2e5d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0370a2f11ac2e5d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0370a2f11ac2e5d3)]
    fn reference_0370a2f11ac2e5d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0370a2f11ac2e5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30594bc004e2902f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30594BC004E2902F,
        GROUP_NAME,
        "count_rust_aqua_black_blue_fuchsia_30594bc004e2902f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30594bc004e2902f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30594bc004e2902f)]
    fn rust_30594bc004e2902f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30594bc004e2902f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30594bc004e2902f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30594BC004E2902F,
        GROUP_NAME,
        "count_rust_aqua_black_blue_fuchsia_30594bc004e2902f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30594bc004e2902f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30594bc004e2902f)]
    fn reference_30594bc004e2902f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30594bc004e2902f"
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
                criterion::BenchmarkId::new(RUST_6C1518D1054705DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c1518d1054705da(regime);
                    bencher.iter(|| rust_6c1518d1054705da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C1518D1054705DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c1518d1054705da(regime);
                    bencher.iter(|| reference_6c1518d1054705da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11F9B70BF9F2A288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11f9b70bf9f2a288(regime);
                    bencher.iter(|| rust_11f9b70bf9f2a288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11F9B70BF9F2A288.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11f9b70bf9f2a288(regime);
                    bencher.iter(|| reference_11f9b70bf9f2a288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76DB32033DAE5820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76db32033dae5820(regime);
                    bencher.iter(|| rust_76db32033dae5820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76DB32033DAE5820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76db32033dae5820(regime);
                    bencher.iter(|| reference_76db32033dae5820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0275AFC80F957700.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0275afc80f957700(regime);
                    bencher.iter(|| rust_0275afc80f957700(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0275AFC80F957700.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0275afc80f957700(regime);
                    bencher.iter(|| reference_0275afc80f957700(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9E38E997159AED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9e38e997159aed9(regime);
                    bencher.iter(|| rust_e9e38e997159aed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9E38E997159AED9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9e38e997159aed9(regime);
                    bencher.iter(|| reference_e9e38e997159aed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B77830D9ED5A1F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b77830d9ed5a1f8(regime);
                    bencher.iter(|| rust_8b77830d9ed5a1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B77830D9ED5A1F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b77830d9ed5a1f8(regime);
                    bencher.iter(|| reference_8b77830d9ed5a1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2360BAED7BF0CF60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2360baed7bf0cf60(regime);
                    bencher.iter(|| rust_2360baed7bf0cf60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2360BAED7BF0CF60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2360baed7bf0cf60(regime);
                    bencher.iter(|| reference_2360baed7bf0cf60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B9D6A333B70D920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b9d6a333b70d920(regime);
                    bencher.iter(|| rust_1b9d6a333b70d920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B9D6A333B70D920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b9d6a333b70d920(regime);
                    bencher.iter(|| reference_1b9d6a333b70d920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB033D4564F93E79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb033d4564f93e79(regime);
                    bencher.iter(|| rust_cb033d4564f93e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB033D4564F93E79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb033d4564f93e79(regime);
                    bencher.iter(|| reference_cb033d4564f93e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2800A29EDD691B51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2800a29edd691b51(regime);
                    bencher.iter(|| rust_2800a29edd691b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2800A29EDD691B51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2800a29edd691b51(regime);
                    bencher.iter(|| reference_2800a29edd691b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A12FC63C1E32E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a12fc63c1e32e6f(regime);
                    bencher.iter(|| rust_7a12fc63c1e32e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A12FC63C1E32E6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a12fc63c1e32e6f(regime);
                    bencher.iter(|| reference_7a12fc63c1e32e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C7FA79E409A4AA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c7fa79e409a4aa7(regime);
                    bencher.iter(|| rust_5c7fa79e409a4aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C7FA79E409A4AA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c7fa79e409a4aa7(regime);
                    bencher.iter(|| reference_5c7fa79e409a4aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_812DB0BC9969ED06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_812db0bc9969ed06(regime);
                    bencher.iter(|| rust_812db0bc9969ed06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_812DB0BC9969ED06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_812db0bc9969ed06(regime);
                    bencher.iter(|| reference_812db0bc9969ed06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3131F75DF2117F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3131f75df2117f(regime);
                    bencher.iter(|| rust_bc3131f75df2117f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3131F75DF2117F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3131f75df2117f(regime);
                    bencher.iter(|| reference_bc3131f75df2117f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC84F1DA0136CBA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc84f1da0136cba3(regime);
                    bencher.iter(|| rust_cc84f1da0136cba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC84F1DA0136CBA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc84f1da0136cba3(regime);
                    bencher.iter(|| reference_cc84f1da0136cba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_913D6B3C979B2A96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_913d6b3c979b2a96(regime);
                    bencher.iter(|| rust_913d6b3c979b2a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_913D6B3C979B2A96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_913d6b3c979b2a96(regime);
                    bencher.iter(|| reference_913d6b3c979b2a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8971FF2E7E595D4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8971ff2e7e595d4c(regime);
                    bencher.iter(|| rust_8971ff2e7e595d4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8971FF2E7E595D4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8971ff2e7e595d4c(regime);
                    bencher.iter(|| reference_8971ff2e7e595d4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E69B81F1DF1E0CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e69b81f1df1e0cdf(regime);
                    bencher.iter(|| rust_e69b81f1df1e0cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E69B81F1DF1E0CDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e69b81f1df1e0cdf(regime);
                    bencher.iter(|| reference_e69b81f1df1e0cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E8B227C01726613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e8b227c01726613(regime);
                    bencher.iter(|| rust_6e8b227c01726613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E8B227C01726613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e8b227c01726613(regime);
                    bencher.iter(|| reference_6e8b227c01726613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42717C3A8A50099F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42717c3a8a50099f(regime);
                    bencher.iter(|| rust_42717c3a8a50099f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42717C3A8A50099F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42717c3a8a50099f(regime);
                    bencher.iter(|| reference_42717c3a8a50099f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ADFE57CC69F111D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8adfe57cc69f111d(regime);
                    bencher.iter(|| rust_8adfe57cc69f111d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ADFE57CC69F111D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8adfe57cc69f111d(regime);
                    bencher.iter(|| reference_8adfe57cc69f111d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9984F88763B1DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9984f88763b1da5(regime);
                    bencher.iter(|| rust_e9984f88763b1da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9984F88763B1DA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9984f88763b1da5(regime);
                    bencher.iter(|| reference_e9984f88763b1da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0370A2F11AC2E5D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0370a2f11ac2e5d3(regime);
                    bencher.iter(|| rust_0370a2f11ac2e5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0370A2F11AC2E5D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0370a2f11ac2e5d3(regime);
                    bencher.iter(|| reference_0370a2f11ac2e5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30594BC004E2902F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30594bc004e2902f(regime);
                    bencher.iter(|| rust_30594bc004e2902f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30594BC004E2902F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30594bc004e2902f(regime);
                    bencher.iter(|| reference_30594bc004e2902f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6C1518D1054705DA , REFERENCE_6C1518D1054705DA , RUST_11F9B70BF9F2A288 , REFERENCE_11F9B70BF9F2A288 , RUST_76DB32033DAE5820 , REFERENCE_76DB32033DAE5820 , RUST_0275AFC80F957700 , REFERENCE_0275AFC80F957700 , RUST_E9E38E997159AED9 , REFERENCE_E9E38E997159AED9 , RUST_8B77830D9ED5A1F8 , REFERENCE_8B77830D9ED5A1F8 , RUST_2360BAED7BF0CF60 , REFERENCE_2360BAED7BF0CF60 , RUST_1B9D6A333B70D920 , REFERENCE_1B9D6A333B70D920 , RUST_CB033D4564F93E79 , REFERENCE_CB033D4564F93E79 , RUST_2800A29EDD691B51 , REFERENCE_2800A29EDD691B51 , RUST_7A12FC63C1E32E6F , REFERENCE_7A12FC63C1E32E6F , RUST_5C7FA79E409A4AA7 , REFERENCE_5C7FA79E409A4AA7 , RUST_812DB0BC9969ED06 , REFERENCE_812DB0BC9969ED06 , RUST_BC3131F75DF2117F , REFERENCE_BC3131F75DF2117F , RUST_CC84F1DA0136CBA3 , REFERENCE_CC84F1DA0136CBA3 , RUST_913D6B3C979B2A96 , REFERENCE_913D6B3C979B2A96 , RUST_8971FF2E7E595D4C , REFERENCE_8971FF2E7E595D4C , RUST_E69B81F1DF1E0CDF , REFERENCE_E69B81F1DF1E0CDF , RUST_6E8B227C01726613 , REFERENCE_6E8B227C01726613 , RUST_42717C3A8A50099F , REFERENCE_42717C3A8A50099F , RUST_8ADFE57CC69F111D , REFERENCE_8ADFE57CC69F111D , RUST_E9984F88763B1DA5 , REFERENCE_E9984F88763B1DA5 , RUST_0370A2F11AC2E5D3 , REFERENCE_0370A2F11AC2E5D3 , RUST_30594BC004E2902F , REFERENCE_30594BC004E2902F] , } , } ,);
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
