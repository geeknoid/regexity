//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(?<keyspace>\\w+)/(?<tableName>\\w+)(-(?<tableId>[0-9a-f]{32}))?/snapshots/(?<tag>.+)$",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?<keyspace>\\w+)/(?<tableName>\\w+)(-(?<tableId>[0-9a-f]{32}))?/snapshots/(?<tag>.+)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(^|[^\\\\])\\(\\?<(\\p{L}[\\p{L}\\p{N}]*)>(.*?[^\\\\])?\\)",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(^|[^\\\\])\\(\\?<(\\p{L}[\\p{L}\\p{N}]*)>(.*?[^\\\\])?\\)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?<payload>[ \t]*([#!].*)?)[#!](?<markup>\\s*@\\s*\\w+.+?)$",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?<payload>[ \t]*([#!].*)?)[#!](?<markup>\\s*@\\s*\\w+.+?)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(\\[|\\()(.+?),\\s*(4(?:\\.\\d+)*)\\s*\\)$",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(\\[|\\()(.+?),\\s*(4(?:\\.\\d+)*)\\s*\\)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(\\[|\\()(.*?),\\s*(\\d+(?:\\.\\d+)*)\\s*(\\)|\\])$",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(\\[|\\()(.*?),\\s*(\\d+(?:\\.\\d+)*)\\s*(\\)|\\])$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(.+?)(([$+][0-9].*)?)", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(.+?)(([$+][0-9].*)?)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d+)(\\.(\\d+))?(\\.(\\d+))?$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d+)(\\.(\\d+))?(\\.(\\d+))?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^([^=]+)(=[\\\"]?([^\\\"]+)[\\\"]?)?$",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^([^=]+)(=[\\\"]?([^\\\"]+)[\\\"]?)?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^([\\d-]+)\\s\\((.*)\\)\\s[^\\s]\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)(\\s[\\d-]+){15}",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^([\\d-]+)\\s\\((.*)\\)\\s[^\\s]\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)(\\s[\\d-]+){15}",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^([+-]?)\\(?\\s?(\\d+d)?\\s?(\\d+h)?\\s?(\\d+m)?\\s?(\\d+s)?\\s?(\\d+ms)?\\s?(\\d+us)?\\s?(\\d+ns)?\\)?$",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^([+-]?)\\(?\\s?(\\d+d)?\\s?(\\d+h)?\\s?(\\d+m)?\\s?(\\d+s)?\\s?(\\d+ms)?\\s?(\\d+us)?\\s?(\\d+ns)?\\)?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(uid|gid)\\s+(\\d+)\\s+(0|-?[1-9]\\d*)\\s*(#.*)?$",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(uid|gid)\\s+(\\d+)\\s+(0|-?[1-9]\\d*)\\s*(#.*)?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(?:[-\\w]+[.])+$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(?:[-\\w]+[.])+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:[-\\w]+[.])+[*](?:[.][-\\w]+)+$",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?:[-\\w]+[.])+[*](?:[.][-\\w]+)+$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?:[-+]?\\d+(?:\\.\\d+)?(?i)[hms])+$",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?:[-+]?\\d+(?:\\.\\d+)?(?i)[hms])+$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z]+(\\.[a-zA-Z_]\\w*)*$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z]+(\\.[a-zA-Z_]\\w*)*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\s*+$", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\s*+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(?:[-\\w]+[.])*[-\\w]+$", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(?:[-\\w]+[.])*[-\\w]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^\\s*\\S+\\s+(?<flag>\\S+)\\s+:?=\\s+(?<value>\\S+)?\\s+\\{[^}]+?\\}\\s+\\{(?<origin>[^}]+)}",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^\\s*\\S+\\s+(?<flag>\\S+)\\s+:?=\\s+(?<value>\\S+)?\\s+\\{[^}]+?\\}\\s+\\{(?<origin>[^}]+)}",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^((?<serverid>.+?)@)?(?<host>.+?)(/(?<servername>.+))?$",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^((?<serverid>.+?)@)?(?<host>.+?)(/(?<servername>.+))?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(.*-)?([0-9]{8}\\.[0-9]{6}-[0-9]+)$",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(.*-)?([0-9]{8}\\.[0-9]{6}-[0-9]+)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.*[.])?Abstract.*$", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.*[.])?Abstract.*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:(?i)GMT)?([+-])?(\\d\\d?)?(:?(\\d\\d?))?$",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:(?i)GMT)?([+-])?(\\d\\d?)?(:?(\\d\\d?))?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:.+\\.)?([a-z0-9-]+)\\.vpce\\.amazonaws\\.(?:com|com\\.cn)$",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:.+\\.)?([a-z0-9-]+)\\.vpce\\.amazonaws\\.(?:com|com\\.cn)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(?:\\w+:)?//", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(?:\\w+:)?//", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^v? (\\d+) \\. (\\d+) \\. (\\d+) (?: - (alpha\\d+ | beta\\d+ | rc\\d+ | SNAPSHOT ) )? $",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^v? (\\d+) \\. (\\d+) \\. (\\d+) (?: - (alpha\\d+ | beta\\d+ | rc\\d+ | SNAPSHOT ) )? $",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\[(.*:.*)\\](?::([\\d\\-]*))?$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\[(.*:.*)\\](?::([\\d\\-]*))?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^jobs/([^/]+)(?:/.*)?$", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^jobs/([^/]+)(?:/.*)?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\"(.+)\".+((?:prio=\\d+ )?(?:os_prio=[^\\s]+ )?.*tid=[^\\s]+(?: nid=[^\\s]+)?|[Ii][Dd]=\\d+) ([^\\[]+)",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\"(.+)\".+((?:prio=\\d+ )?(?:os_prio=[^\\s]+ )?.*tid=[^\\s]+(?: nid=[^\\s]+)?|[Ii][Dd]=\\d+) ([^\\[]+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^/[A-Za-z_]\\w*(?:/.*)?", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^/[A-Za-z_]\\w*(?:/.*)?", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    ".*/(?<keyspace>\\w+)/(?<tableName>\\w+)/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-]+)\\.(?<ext>[\\w]+)$",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    ".*/(?<keyspace>\\w+)/(?<tableName>\\w+)/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-]+)\\.(?<ext>[\\w]+)$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "- (?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)($| )",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "- (?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)($| )",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1336usize,
        id: "1c0ac17fcff407bf",
        pattern: "(?<keyspace>\\w+)/(?<tableName>\\w+)(-(?<tableId>[0-9a-f]{32}))?/snapshots/(?<tag>.+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/snapshot/SnapshotLoader.java",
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
        index: 2949usize,
        id: "f78c2a03ee9af952",
        pattern: "(^|[^\\\\])\\(\\?<(\\p{L}[\\p{L}\\p{N}]*)>(.*?[^\\\\])?\\)",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-server/ktor-server-core/common/src/io/ktor/server/routing/RegexRouting.kt",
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
        index: 9368usize,
        id: "5c37a18e3240e218",
        pattern: "^(?<payload>[ \t]*([#!].*)?)[#!](?<markup>\\s*@\\s*\\w+.+?)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.javadoc/share/classes/jdk/javadoc/internal/doclets/formats/html/taglets/snippet/Parser.java",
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
        index: 9940usize,
        id: "db55a1337014cf67",
        pattern: "^(\\[|\\()(.+?),\\s*(4(?:\\.\\d+)*)\\s*\\)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-cli/src/main/java/org/apache/maven/cling/invoker/mvnup/goals/EnforcerVersionRangeStrategy.java",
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
        index: 9939usize,
        id: "db3bc0d688bca3b7",
        pattern: "^(\\[|\\()(.*?),\\s*(\\d+(?:\\.\\d+)*)\\s*(\\)|\\])$",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-cli/src/main/java/org/apache/maven/cling/invoker/mvnup/goals/EnforcerVersionRangeStrategy.java",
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
        index: 8927usize,
        id: "f34069869780d6cc",
        pattern: "^(.+?)(([$+][0-9].*)?)",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/eclipsePlugin/src/de/tobject/findbugs/reporter/MarkerUtil.java",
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
        index: 9959usize,
        id: "70b0de3e3dfa6515",
        pattern: "^(\\d+)(\\.(\\d+))?(\\.(\\d+))?$",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/web/accept/SemanticApiVersionParser.java",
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
        index: 9795usize,
        id: "ed48bbc7628b0d2d",
        pattern: "^([^=]+)(=[\\\"]?([^\\\"]+)[\\\"]?)?$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/codec-http/src/main/java/io/netty/handler/codec/http/websocketx/extensions/WebSocketExtensionUtil.java",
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
        index: 9721usize,
        id: "386f8ef69d1d050b",
        pattern: "^([\\d-]+)\\s\\((.*)\\)\\s[^\\s]\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)\\s([\\d-]+\\s){7}(\\d+)\\s(\\d+)(\\s[\\d-]+){15}",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/util/ProcfsBasedProcessTree.java",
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
        index: 9626usize,
        id: "0578c38c2b5acb20",
        pattern: "^([+-]?)\\(?\\s?(\\d+d)?\\s?(\\d+h)?\\s?(\\d+m)?\\s?(\\d+s)?\\s?(\\d+ms)?\\s?(\\d+us)?\\s?(\\d+ns)?\\)?$",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-context/src/main/java/org/springframework/format/datetime/standard/DurationFormatterUtils.java",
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
        index: 10275usize,
        id: "b9a885ded57430ea",
        pattern: "^(uid|gid)\\s+(\\d+)\\s+(0|-?[1-9]\\d*)\\s*(#.*)?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/security/ShellBasedIdMapping.java",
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
        index: 9132usize,
        id: "3ba4d26625bb8937",
        pattern: "^(?:[-\\w]+[.])+$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/settings/AbstractScopedSettings.java",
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
        index: 9133usize,
        id: "1fea1ee5248ec66f",
        pattern: "^(?:[-\\w]+[.])+[*](?:[.][-\\w]+)+$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/settings/AbstractScopedSettings.java",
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
        index: 9130usize,
        id: "b75e6c5af2e50eb9",
        pattern: "^(?:[-+]?\\d+(?:\\.\\d+)?(?i)[hms])+$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/DurationConverter.java",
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
        index: 11617usize,
        id: "79099a60b06a5f97",
        pattern: "^[a-z]+(\\.[a-zA-Z_]\\w*)*$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/PackageNameCheck.java",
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
        index: 12122usize,
        id: "80ba74e85641d6bd",
        pattern: "^\\s*+$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/annotation/SuppressWarningsCheck.java",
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
        index: 9131usize,
        id: "eec1acebab5cde35",
        pattern: "^(?:[-\\w]+[.])*[-\\w]+$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/settings/AbstractScopedSettings.java",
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
        index: 12199usize,
        id: "6a523a37359b7f89",
        pattern: "^\\s*\\S+\\s+(?<flag>\\S+)\\s+:?=\\s+(?<value>\\S+)?\\s+\\{[^}]+?\\}\\s+\\{(?<origin>[^}]+)}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/distribution/tools/server-cli/src/main/java/org/elasticsearch/server/cli/JvmOption.java",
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
        index: 8785usize,
        id: "9f3d6ba0bafd57fd",
        pattern: "^((?<serverid>.+?)@)?(?<host>.+?)(/(?<servername>.+))?$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.hotspot.agent/share/classes/sun/jvm/hotspot/RMIHelper.java",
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
        index: 8872usize,
        id: "5c9eef2a0b1fc4e5",
        pattern: "^(.*-)?([0-9]{8}\\.[0-9]{6}-[0-9]+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-impl/src/main/java/org/apache/maven/impl/DefaultModelVersionParser.java",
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
        index: 8901usize,
        id: "a7862244e5265eb9",
        pattern: "^(.*[.])?Abstract.*$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/coding/IllegalTypeCheck.java",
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
        index: 9035usize,
        id: "cd62739e53270c7b",
        pattern: "^(?:(?i)GMT)?([+-])?(\\d\\d?)?(:?(\\d\\d?))?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/commons-lang/blob/e073d5dc20ab6e011a59eefda83bc3a43a83dc4b/src/main/java/org/apache/commons/lang3/time/FastTimeZone.java",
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
        index: 9061usize,
        id: "f39f0f2270cfcbd2",
        pattern: "^(?:.+\\.)?([a-z0-9-]+)\\.vpce\\.amazonaws\\.(?:com|com\\.cn)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-aws/src/main/java/org/apache/hadoop/fs/s3a/DefaultS3ClientFactory.java",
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
        index: 9226usize,
        id: "d7965e63e36cefe8",
        pattern: "^(?:\\w+:)?//",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/util/StringHelper.java",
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
        index: 12915usize,
        id: "b7b1d973e7b91bf7",
        pattern: "^v? (\\d+) \\. (\\d+) \\. (\\d+) (?: - (alpha\\d+ | beta\\d+ | rc\\d+ | SNAPSHOT ) )? $",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/release/QualifiedVersion.java",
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
        index: 11878usize,
        id: "05aeed21effd7337",
        pattern: "^\\[(.*:.*)\\](?::([\\d\\-]*))?$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/transport/TcpTransport.java",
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
        index: 12685usize,
        id: "4ae84dd6b25a0a5b",
        pattern: "^jobs/([^/]+)(?:/.*)?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime-web/src/main/java/org/apache/flink/runtime/webmonitor/history/AbstractHistoryServerHandler.java",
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
        index: 8615usize,
        id: "bf233d44fefffb8d",
        pattern: "^\"(.+)\".+((?:prio=\\d+ )?(?:os_prio=[^\\s]+ )?.*tid=[^\\s]+(?: nid=[^\\s]+)?|[Ii][Dd]=\\d+) ([^\\[]+)",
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
        index: 10451usize,
        id: "3db8cb8f983557a6",
        pattern: "^/[A-Za-z_]\\w*(?:/.*)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/webapp/Router.java",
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
        index: 3438usize,
        id: "77fa56ab70257903",
        pattern: ".*/(?<keyspace>\\w+)/(?<tableName>\\w+)/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-]+)\\.(?<ext>[\\w]+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/io/sstable/Descriptor.java",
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
        index: 1708usize,
        id: "730eeb3c2e5735e0",
        pattern: "(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/taglet/JSpec.java",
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
        index: 3288usize,
        id: "decd4c835f36e82a",
        pattern: "- (?<groupId>[^ ]*?):(?<artifactId>[^ ]*?):(?:(?<classifier>[^ ]*?):)?(?<version>[^ ]*?)($| )",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/utils/notice/NoticeParser.java",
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
    fn setup_native_1c0ac17fcff407bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C0AC17FCFF407BF,
        GROUP_NAME,
        "count_java_keyspace_w_tablename_w_1c0ac17fcff407bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c0ac17fcff407bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c0ac17fcff407bf)]
    fn native_1c0ac17fcff407bf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c0ac17fcff407bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c0ac17fcff407bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C0AC17FCFF407BF,
        GROUP_NAME,
        "count_rust_keyspace_w_tablename_w_1c0ac17fcff407bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c0ac17fcff407bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c0ac17fcff407bf)]
    fn rust_1c0ac17fcff407bf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c0ac17fcff407bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c0ac17fcff407bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C0AC17FCFF407BF,
        GROUP_NAME,
        "count_rust_keyspace_w_tablename_w_1c0ac17fcff407bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c0ac17fcff407bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c0ac17fcff407bf)]
    fn reference_1c0ac17fcff407bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c0ac17fcff407bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f78c2a03ee9af952(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F78C2A03EE9AF952,
        GROUP_NAME,
        "count_java_p_l_p_l_f78c2a03ee9af952"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::space_run(args = (8usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::alternating(args = (10usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f78c2a03ee9af952)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f78c2a03ee9af952)]
    fn native_f78c2a03ee9af952(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f78c2a03ee9af952"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f78c2a03ee9af952(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F78C2A03EE9AF952,
        GROUP_NAME,
        "count_rust_p_l_p_l_f78c2a03ee9af952"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f78c2a03ee9af952)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f78c2a03ee9af952)]
    fn rust_f78c2a03ee9af952(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f78c2a03ee9af952"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f78c2a03ee9af952(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F78C2A03EE9AF952,
        GROUP_NAME,
        "count_rust_p_l_p_l_f78c2a03ee9af952"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f78c2a03ee9af952)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f78c2a03ee9af952)]
    fn reference_f78c2a03ee9af952(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f78c2a03ee9af952"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c37a18e3240e218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C37A18E3240E218,
        GROUP_NAME,
        "count_java_payload_markup_s_s_5c37a18e3240e218"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c37a18e3240e218)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c37a18e3240e218)]
    fn native_5c37a18e3240e218(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c37a18e3240e218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c37a18e3240e218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C37A18E3240E218,
        GROUP_NAME,
        "count_rust_payload_markup_s_s_5c37a18e3240e218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c37a18e3240e218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c37a18e3240e218)]
    fn rust_5c37a18e3240e218(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c37a18e3240e218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c37a18e3240e218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C37A18E3240E218,
        GROUP_NAME,
        "count_rust_payload_markup_s_s_5c37a18e3240e218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c37a18e3240e218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c37a18e3240e218)]
    fn reference_5c37a18e3240e218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c37a18e3240e218"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db55a1337014cf67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB55A1337014CF67,
        GROUP_NAME,
        "count_java_s_4_d_s_db55a1337014cf67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db55a1337014cf67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db55a1337014cf67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db55a1337014cf67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db55a1337014cf67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db55a1337014cf67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db55a1337014cf67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db55a1337014cf67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db55a1337014cf67)]
    #[bench::space_run(args = (8usize), setup = setup_native_db55a1337014cf67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db55a1337014cf67)]
    #[bench::alternating(args = (10usize), setup = setup_native_db55a1337014cf67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db55a1337014cf67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db55a1337014cf67)]
    fn native_db55a1337014cf67(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db55a1337014cf67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db55a1337014cf67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB55A1337014CF67,
        GROUP_NAME,
        "count_rust_s_4_d_s_db55a1337014cf67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db55a1337014cf67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db55a1337014cf67)]
    fn rust_db55a1337014cf67(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db55a1337014cf67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db55a1337014cf67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB55A1337014CF67,
        GROUP_NAME,
        "count_rust_s_4_d_s_db55a1337014cf67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db55a1337014cf67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db55a1337014cf67)]
    fn reference_db55a1337014cf67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db55a1337014cf67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db3bc0d688bca3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB3BC0D688BCA3B7,
        GROUP_NAME,
        "count_java_s_d_d_s_db3bc0d688bca3b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db3bc0d688bca3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db3bc0d688bca3b7)]
    fn native_db3bc0d688bca3b7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db3bc0d688bca3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db3bc0d688bca3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB3BC0D688BCA3B7,
        GROUP_NAME,
        "count_rust_s_d_d_s_db3bc0d688bca3b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db3bc0d688bca3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db3bc0d688bca3b7)]
    fn rust_db3bc0d688bca3b7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db3bc0d688bca3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db3bc0d688bca3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB3BC0D688BCA3B7,
        GROUP_NAME,
        "count_rust_s_d_d_s_db3bc0d688bca3b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db3bc0d688bca3b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db3bc0d688bca3b7)]
    fn reference_db3bc0d688bca3b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db3bc0d688bca3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f34069869780d6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F34069869780D6CC, GROUP_NAME, "count_java_0_9_f34069869780d6cc")]
    #[bench::empty(args = (0usize), setup = setup_native_f34069869780d6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f34069869780d6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f34069869780d6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f34069869780d6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f34069869780d6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f34069869780d6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f34069869780d6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f34069869780d6cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_f34069869780d6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f34069869780d6cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_f34069869780d6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f34069869780d6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f34069869780d6cc)]
    fn native_f34069869780d6cc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f34069869780d6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f34069869780d6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F34069869780D6CC, GROUP_NAME, "count_rust_0_9_f34069869780d6cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f34069869780d6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f34069869780d6cc)]
    fn rust_f34069869780d6cc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f34069869780d6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f34069869780d6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F34069869780D6CC,
        GROUP_NAME,
        "count_rust_0_9_f34069869780d6cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f34069869780d6cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f34069869780d6cc)]
    fn reference_f34069869780d6cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f34069869780d6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70b0de3e3dfa6515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70B0DE3E3DFA6515,
        GROUP_NAME,
        "count_java_d_d_d_70b0de3e3dfa6515"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::space_run(args = (8usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::alternating(args = (10usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70b0de3e3dfa6515)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70b0de3e3dfa6515)]
    fn native_70b0de3e3dfa6515(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70b0de3e3dfa6515"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70b0de3e3dfa6515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70B0DE3E3DFA6515, GROUP_NAME, "count_rust_d_d_d_70b0de3e3dfa6515")]
    #[bench::empty(args = (0usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70b0de3e3dfa6515)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70b0de3e3dfa6515)]
    fn rust_70b0de3e3dfa6515(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70b0de3e3dfa6515"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70b0de3e3dfa6515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70B0DE3E3DFA6515,
        GROUP_NAME,
        "count_rust_d_d_d_70b0de3e3dfa6515"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70b0de3e3dfa6515)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70b0de3e3dfa6515)]
    fn reference_70b0de3e3dfa6515(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70b0de3e3dfa6515"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed48bbc7628b0d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED48BBC7628B0D2D,
        GROUP_NAME,
        "count_java_pattern_ed48bbc7628b0d2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed48bbc7628b0d2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed48bbc7628b0d2d)]
    fn native_ed48bbc7628b0d2d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed48bbc7628b0d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed48bbc7628b0d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED48BBC7628B0D2D,
        GROUP_NAME,
        "count_rust_pattern_ed48bbc7628b0d2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed48bbc7628b0d2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed48bbc7628b0d2d)]
    fn rust_ed48bbc7628b0d2d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed48bbc7628b0d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed48bbc7628b0d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED48BBC7628B0D2D,
        GROUP_NAME,
        "count_rust_pattern_ed48bbc7628b0d2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed48bbc7628b0d2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed48bbc7628b0d2d)]
    fn reference_ed48bbc7628b0d2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed48bbc7628b0d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_386f8ef69d1d050b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_386F8EF69D1D050B,
        GROUP_NAME,
        "count_java_d_s_s_s_386f8ef69d1d050b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::space_run(args = (8usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::alternating(args = (10usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_386f8ef69d1d050b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_386f8ef69d1d050b)]
    fn native_386f8ef69d1d050b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_386f8ef69d1d050b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_386f8ef69d1d050b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_386F8EF69D1D050B,
        GROUP_NAME,
        "count_rust_d_s_s_s_386f8ef69d1d050b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_386f8ef69d1d050b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_386f8ef69d1d050b)]
    fn rust_386f8ef69d1d050b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_386f8ef69d1d050b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_386f8ef69d1d050b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_386F8EF69D1D050B,
        GROUP_NAME,
        "count_rust_d_s_s_s_386f8ef69d1d050b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_386f8ef69d1d050b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_386f8ef69d1d050b)]
    fn reference_386f8ef69d1d050b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_386f8ef69d1d050b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0578c38c2b5acb20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0578C38C2B5ACB20,
        GROUP_NAME,
        "count_java_s_d_d_s_0578c38c2b5acb20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::space_run(args = (8usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::alternating(args = (10usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0578c38c2b5acb20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0578c38c2b5acb20)]
    fn native_0578c38c2b5acb20(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0578c38c2b5acb20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0578c38c2b5acb20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0578C38C2B5ACB20,
        GROUP_NAME,
        "count_rust_s_d_d_s_0578c38c2b5acb20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0578c38c2b5acb20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0578c38c2b5acb20)]
    fn rust_0578c38c2b5acb20(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0578c38c2b5acb20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0578c38c2b5acb20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0578C38C2B5ACB20,
        GROUP_NAME,
        "count_rust_s_d_d_s_0578c38c2b5acb20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0578c38c2b5acb20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0578c38c2b5acb20)]
    fn reference_0578c38c2b5acb20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0578c38c2b5acb20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9a885ded57430ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9A885DED57430EA,
        GROUP_NAME,
        "count_java_uid_gid_s_d_b9a885ded57430ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9a885ded57430ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9a885ded57430ea)]
    fn native_b9a885ded57430ea(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9a885ded57430ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9a885ded57430ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9A885DED57430EA,
        GROUP_NAME,
        "count_rust_uid_gid_s_d_b9a885ded57430ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9a885ded57430ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9a885ded57430ea)]
    fn rust_b9a885ded57430ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9a885ded57430ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9a885ded57430ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9A885DED57430EA,
        GROUP_NAME,
        "count_rust_uid_gid_s_d_b9a885ded57430ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9a885ded57430ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9a885ded57430ea)]
    fn reference_b9a885ded57430ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9a885ded57430ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ba4d26625bb8937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3BA4D26625BB8937, GROUP_NAME, "count_java_w_3ba4d26625bb8937")]
    #[bench::empty(args = (0usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ba4d26625bb8937)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ba4d26625bb8937)]
    fn native_3ba4d26625bb8937(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ba4d26625bb8937"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ba4d26625bb8937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BA4D26625BB8937, GROUP_NAME, "count_rust_w_3ba4d26625bb8937")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ba4d26625bb8937)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ba4d26625bb8937)]
    fn rust_3ba4d26625bb8937(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ba4d26625bb8937"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ba4d26625bb8937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BA4D26625BB8937,
        GROUP_NAME,
        "count_rust_w_3ba4d26625bb8937"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ba4d26625bb8937)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ba4d26625bb8937)]
    fn reference_3ba4d26625bb8937(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ba4d26625bb8937"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fea1ee5248ec66f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1FEA1EE5248EC66F, GROUP_NAME, "count_java_w_w_1fea1ee5248ec66f")]
    #[bench::empty(args = (0usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fea1ee5248ec66f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fea1ee5248ec66f)]
    fn native_1fea1ee5248ec66f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fea1ee5248ec66f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fea1ee5248ec66f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1FEA1EE5248EC66F, GROUP_NAME, "count_rust_w_w_1fea1ee5248ec66f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fea1ee5248ec66f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fea1ee5248ec66f)]
    fn rust_1fea1ee5248ec66f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fea1ee5248ec66f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fea1ee5248ec66f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FEA1EE5248EC66F,
        GROUP_NAME,
        "count_rust_w_w_1fea1ee5248ec66f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fea1ee5248ec66f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fea1ee5248ec66f)]
    fn reference_1fea1ee5248ec66f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fea1ee5248ec66f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b75e6c5af2e50eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B75E6C5AF2E50EB9,
        GROUP_NAME,
        "count_java_d_d_i_hms_b75e6c5af2e50eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b75e6c5af2e50eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b75e6c5af2e50eb9)]
    fn native_b75e6c5af2e50eb9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b75e6c5af2e50eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b75e6c5af2e50eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B75E6C5AF2E50EB9,
        GROUP_NAME,
        "count_rust_d_d_i_hms_b75e6c5af2e50eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b75e6c5af2e50eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b75e6c5af2e50eb9)]
    fn rust_b75e6c5af2e50eb9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b75e6c5af2e50eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b75e6c5af2e50eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B75E6C5AF2E50EB9,
        GROUP_NAME,
        "count_rust_d_d_i_hms_b75e6c5af2e50eb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b75e6c5af2e50eb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b75e6c5af2e50eb9)]
    fn reference_b75e6c5af2e50eb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b75e6c5af2e50eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79099a60b06a5f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79099A60B06A5F97,
        GROUP_NAME,
        "count_java_a_z_a_za_79099a60b06a5f97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::space_run(args = (8usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::alternating(args = (10usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79099a60b06a5f97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79099a60b06a5f97)]
    fn native_79099a60b06a5f97(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79099a60b06a5f97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79099a60b06a5f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79099A60B06A5F97,
        GROUP_NAME,
        "count_rust_a_z_a_za_79099a60b06a5f97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79099a60b06a5f97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79099a60b06a5f97)]
    fn rust_79099a60b06a5f97(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79099a60b06a5f97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79099a60b06a5f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79099A60B06A5F97,
        GROUP_NAME,
        "count_rust_a_z_a_za_79099a60b06a5f97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79099a60b06a5f97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79099a60b06a5f97)]
    fn reference_79099a60b06a5f97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79099a60b06a5f97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80ba74e85641d6bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_80BA74E85641D6BD, GROUP_NAME, "count_java_s_80ba74e85641d6bd")]
    #[bench::empty(args = (0usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80ba74e85641d6bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80ba74e85641d6bd)]
    fn native_80ba74e85641d6bd(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80ba74e85641d6bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ba74e85641d6bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80BA74E85641D6BD, GROUP_NAME, "count_rust_s_80ba74e85641d6bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ba74e85641d6bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ba74e85641d6bd)]
    fn rust_80ba74e85641d6bd(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ba74e85641d6bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ba74e85641d6bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80BA74E85641D6BD,
        GROUP_NAME,
        "count_rust_s_80ba74e85641d6bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ba74e85641d6bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ba74e85641d6bd)]
    fn reference_80ba74e85641d6bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ba74e85641d6bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eec1acebab5cde35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EEC1ACEBAB5CDE35, GROUP_NAME, "count_java_w_w_eec1acebab5cde35")]
    #[bench::empty(args = (0usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::space_run(args = (8usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::alternating(args = (10usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eec1acebab5cde35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eec1acebab5cde35)]
    fn native_eec1acebab5cde35(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eec1acebab5cde35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eec1acebab5cde35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EEC1ACEBAB5CDE35, GROUP_NAME, "count_rust_w_w_eec1acebab5cde35")]
    #[bench::empty(args = (0usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eec1acebab5cde35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eec1acebab5cde35)]
    fn rust_eec1acebab5cde35(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eec1acebab5cde35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eec1acebab5cde35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEC1ACEBAB5CDE35,
        GROUP_NAME,
        "count_rust_w_w_eec1acebab5cde35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eec1acebab5cde35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eec1acebab5cde35)]
    fn reference_eec1acebab5cde35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eec1acebab5cde35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a523a37359b7f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A523A37359B7F89,
        GROUP_NAME,
        "count_java_s_s_s_flag_6a523a37359b7f89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a523a37359b7f89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a523a37359b7f89)]
    fn native_6a523a37359b7f89(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a523a37359b7f89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a523a37359b7f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A523A37359B7F89,
        GROUP_NAME,
        "count_rust_s_s_s_flag_6a523a37359b7f89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a523a37359b7f89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a523a37359b7f89)]
    fn rust_6a523a37359b7f89(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a523a37359b7f89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a523a37359b7f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A523A37359B7F89,
        GROUP_NAME,
        "count_rust_s_s_s_flag_6a523a37359b7f89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a523a37359b7f89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a523a37359b7f89)]
    fn reference_6a523a37359b7f89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a523a37359b7f89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f3d6ba0bafd57fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F3D6BA0BAFD57FD,
        GROUP_NAME,
        "count_java_serverid_host_servername_9f3d6ba0bafd57fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f3d6ba0bafd57fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f3d6ba0bafd57fd)]
    fn native_9f3d6ba0bafd57fd(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f3d6ba0bafd57fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f3d6ba0bafd57fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F3D6BA0BAFD57FD,
        GROUP_NAME,
        "count_rust_serverid_host_servername_9f3d6ba0bafd57fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f3d6ba0bafd57fd)]
    fn rust_9f3d6ba0bafd57fd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f3d6ba0bafd57fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f3d6ba0bafd57fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F3D6BA0BAFD57FD,
        GROUP_NAME,
        "count_rust_serverid_host_servername_9f3d6ba0bafd57fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f3d6ba0bafd57fd)]
    fn reference_9f3d6ba0bafd57fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f3d6ba0bafd57fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c9eef2a0b1fc4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C9EEF2A0B1FC4E5,
        GROUP_NAME,
        "count_java_0_9_8_0_5c9eef2a0b1fc4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c9eef2a0b1fc4e5)]
    fn native_5c9eef2a0b1fc4e5(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c9eef2a0b1fc4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c9eef2a0b1fc4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C9EEF2A0B1FC4E5,
        GROUP_NAME,
        "count_rust_0_9_8_0_5c9eef2a0b1fc4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c9eef2a0b1fc4e5)]
    fn rust_5c9eef2a0b1fc4e5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c9eef2a0b1fc4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c9eef2a0b1fc4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C9EEF2A0B1FC4E5,
        GROUP_NAME,
        "count_rust_0_9_8_0_5c9eef2a0b1fc4e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c9eef2a0b1fc4e5)]
    fn reference_5c9eef2a0b1fc4e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c9eef2a0b1fc4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7862244e5265eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7862244E5265EB9,
        GROUP_NAME,
        "count_java_abstract_a7862244e5265eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7862244e5265eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7862244e5265eb9)]
    fn native_a7862244e5265eb9(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7862244e5265eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7862244e5265eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7862244E5265EB9,
        GROUP_NAME,
        "count_rust_abstract_a7862244e5265eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7862244e5265eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7862244e5265eb9)]
    fn rust_a7862244e5265eb9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7862244e5265eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7862244e5265eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7862244E5265EB9,
        GROUP_NAME,
        "count_rust_abstract_a7862244e5265eb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7862244e5265eb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7862244e5265eb9)]
    fn reference_a7862244e5265eb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7862244e5265eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd62739e53270c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD62739E53270C7B,
        GROUP_NAME,
        "count_java_i_gmt_d_d_cd62739e53270c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd62739e53270c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd62739e53270c7b)]
    fn native_cd62739e53270c7b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd62739e53270c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd62739e53270c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD62739E53270C7B,
        GROUP_NAME,
        "count_rust_i_gmt_d_d_cd62739e53270c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd62739e53270c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd62739e53270c7b)]
    fn rust_cd62739e53270c7b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd62739e53270c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd62739e53270c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD62739E53270C7B,
        GROUP_NAME,
        "count_rust_i_gmt_d_d_cd62739e53270c7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd62739e53270c7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd62739e53270c7b)]
    fn reference_cd62739e53270c7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd62739e53270c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f39f0f2270cfcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F39F0F2270CFCBD2,
        GROUP_NAME,
        "count_java_a_z0_9_vpce_f39f0f2270cfcbd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f39f0f2270cfcbd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f39f0f2270cfcbd2)]
    fn native_f39f0f2270cfcbd2(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f39f0f2270cfcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f39f0f2270cfcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F39F0F2270CFCBD2,
        GROUP_NAME,
        "count_rust_a_z0_9_vpce_f39f0f2270cfcbd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f39f0f2270cfcbd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f39f0f2270cfcbd2)]
    fn rust_f39f0f2270cfcbd2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f39f0f2270cfcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f39f0f2270cfcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F39F0F2270CFCBD2,
        GROUP_NAME,
        "count_rust_a_z0_9_vpce_f39f0f2270cfcbd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f39f0f2270cfcbd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f39f0f2270cfcbd2)]
    fn reference_f39f0f2270cfcbd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f39f0f2270cfcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7965e63e36cefe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D7965E63E36CEFE8, GROUP_NAME, "count_java_w_d7965e63e36cefe8")]
    #[bench::empty(args = (0usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7965e63e36cefe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7965e63e36cefe8)]
    fn native_d7965e63e36cefe8(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7965e63e36cefe8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7965e63e36cefe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7965E63E36CEFE8, GROUP_NAME, "count_rust_w_d7965e63e36cefe8")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7965e63e36cefe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7965e63e36cefe8)]
    fn rust_d7965e63e36cefe8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7965e63e36cefe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7965e63e36cefe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7965E63E36CEFE8,
        GROUP_NAME,
        "count_rust_w_d7965e63e36cefe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7965e63e36cefe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7965e63e36cefe8)]
    fn reference_d7965e63e36cefe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7965e63e36cefe8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7b1d973e7b91bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7B1D973E7B91BF7,
        GROUP_NAME,
        "count_java_v_d_d_d_b7b1d973e7b91bf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7b1d973e7b91bf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7b1d973e7b91bf7)]
    fn native_b7b1d973e7b91bf7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7b1d973e7b91bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7b1d973e7b91bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7B1D973E7B91BF7,
        GROUP_NAME,
        "count_rust_v_d_d_d_b7b1d973e7b91bf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7b1d973e7b91bf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7b1d973e7b91bf7)]
    fn rust_b7b1d973e7b91bf7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7b1d973e7b91bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7b1d973e7b91bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7B1D973E7B91BF7,
        GROUP_NAME,
        "count_rust_v_d_d_d_b7b1d973e7b91bf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7b1d973e7b91bf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7b1d973e7b91bf7)]
    fn reference_b7b1d973e7b91bf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7b1d973e7b91bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05aeed21effd7337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_05AEED21EFFD7337, GROUP_NAME, "count_java_d_05aeed21effd7337")]
    #[bench::empty(args = (0usize), setup = setup_native_05aeed21effd7337)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05aeed21effd7337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05aeed21effd7337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05aeed21effd7337)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05aeed21effd7337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05aeed21effd7337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05aeed21effd7337)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05aeed21effd7337)]
    #[bench::space_run(args = (8usize), setup = setup_native_05aeed21effd7337)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05aeed21effd7337)]
    #[bench::alternating(args = (10usize), setup = setup_native_05aeed21effd7337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05aeed21effd7337)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05aeed21effd7337)]
    fn native_05aeed21effd7337(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05aeed21effd7337"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05aeed21effd7337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05AEED21EFFD7337, GROUP_NAME, "count_rust_d_05aeed21effd7337")]
    #[bench::empty(args = (0usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05aeed21effd7337)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05aeed21effd7337)]
    fn rust_05aeed21effd7337(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05aeed21effd7337"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05aeed21effd7337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05AEED21EFFD7337,
        GROUP_NAME,
        "count_rust_d_05aeed21effd7337"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05aeed21effd7337)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05aeed21effd7337)]
    fn reference_05aeed21effd7337(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05aeed21effd7337"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ae84dd6b25a0a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AE84DD6B25A0A5B,
        GROUP_NAME,
        "count_java_jobs_4ae84dd6b25a0a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ae84dd6b25a0a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ae84dd6b25a0a5b)]
    fn native_4ae84dd6b25a0a5b(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ae84dd6b25a0a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ae84dd6b25a0a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4AE84DD6B25A0A5B, GROUP_NAME, "count_rust_jobs_4ae84dd6b25a0a5b")]
    #[bench::empty(args = (0usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ae84dd6b25a0a5b)]
    fn rust_4ae84dd6b25a0a5b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ae84dd6b25a0a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ae84dd6b25a0a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AE84DD6B25A0A5B,
        GROUP_NAME,
        "count_rust_jobs_4ae84dd6b25a0a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ae84dd6b25a0a5b)]
    fn reference_4ae84dd6b25a0a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ae84dd6b25a0a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf233d44fefffb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF233D44FEFFFB8D,
        GROUP_NAME,
        "count_java_prio_d_os_prio_bf233d44fefffb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf233d44fefffb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf233d44fefffb8d)]
    fn native_bf233d44fefffb8d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf233d44fefffb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf233d44fefffb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF233D44FEFFFB8D,
        GROUP_NAME,
        "count_rust_prio_d_os_prio_bf233d44fefffb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf233d44fefffb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf233d44fefffb8d)]
    fn rust_bf233d44fefffb8d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf233d44fefffb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf233d44fefffb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF233D44FEFFFB8D,
        GROUP_NAME,
        "count_rust_prio_d_os_prio_bf233d44fefffb8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf233d44fefffb8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf233d44fefffb8d)]
    fn reference_bf233d44fefffb8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf233d44fefffb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3db8cb8f983557a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DB8CB8F983557A6,
        GROUP_NAME,
        "count_java_a_za_z_w_3db8cb8f983557a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3db8cb8f983557a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3db8cb8f983557a6)]
    fn native_3db8cb8f983557a6(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3db8cb8f983557a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db8cb8f983557a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DB8CB8F983557A6,
        GROUP_NAME,
        "count_rust_a_za_z_w_3db8cb8f983557a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db8cb8f983557a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db8cb8f983557a6)]
    fn rust_3db8cb8f983557a6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db8cb8f983557a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db8cb8f983557a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB8CB8F983557A6,
        GROUP_NAME,
        "count_rust_a_za_z_w_3db8cb8f983557a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db8cb8f983557a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db8cb8f983557a6)]
    fn reference_3db8cb8f983557a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db8cb8f983557a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77fa56ab70257903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77FA56AB70257903,
        GROUP_NAME,
        "count_java_keyspace_w_tablename_w_77fa56ab70257903"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77fa56ab70257903)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77fa56ab70257903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77fa56ab70257903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77fa56ab70257903)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77fa56ab70257903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77fa56ab70257903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77fa56ab70257903)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77fa56ab70257903)]
    #[bench::space_run(args = (8usize), setup = setup_native_77fa56ab70257903)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77fa56ab70257903)]
    #[bench::alternating(args = (10usize), setup = setup_native_77fa56ab70257903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77fa56ab70257903)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77fa56ab70257903)]
    fn native_77fa56ab70257903(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77fa56ab70257903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77fa56ab70257903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77FA56AB70257903,
        GROUP_NAME,
        "count_rust_keyspace_w_tablename_w_77fa56ab70257903"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77fa56ab70257903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77fa56ab70257903)]
    fn rust_77fa56ab70257903(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77fa56ab70257903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77fa56ab70257903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77FA56AB70257903,
        GROUP_NAME,
        "count_rust_keyspace_w_tablename_w_77fa56ab70257903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77fa56ab70257903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77fa56ab70257903)]
    fn reference_77fa56ab70257903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77fa56ab70257903"
        );
        std::hint::black_box(result)
    }
    fn setup_native_730eeb3c2e5735e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_730EEB3C2E5735E0,
        GROUP_NAME,
        "count_java_s_preview_a_z0_730eeb3c2e5735e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_730eeb3c2e5735e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_730eeb3c2e5735e0)]
    fn native_730eeb3c2e5735e0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_730eeb3c2e5735e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_730eeb3c2e5735e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_730EEB3C2E5735E0,
        GROUP_NAME,
        "count_rust_s_preview_a_z0_730eeb3c2e5735e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_730eeb3c2e5735e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_730eeb3c2e5735e0)]
    fn rust_730eeb3c2e5735e0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_730eeb3c2e5735e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_730eeb3c2e5735e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_730EEB3C2E5735E0,
        GROUP_NAME,
        "count_rust_s_preview_a_z0_730eeb3c2e5735e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_730eeb3c2e5735e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_730eeb3c2e5735e0)]
    fn reference_730eeb3c2e5735e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_730eeb3c2e5735e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_decd4c835f36e82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DECD4C835F36E82A,
        GROUP_NAME,
        "count_java_groupid_artifactid_classifie_decd4c835f36e82a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::space_run(args = (8usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::alternating(args = (10usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_decd4c835f36e82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_decd4c835f36e82a)]
    fn native_decd4c835f36e82a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_decd4c835f36e82a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_decd4c835f36e82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DECD4C835F36E82A,
        GROUP_NAME,
        "count_rust_groupid_artifactid_classifie_decd4c835f36e82a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_decd4c835f36e82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_decd4c835f36e82a)]
    fn rust_decd4c835f36e82a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_decd4c835f36e82a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_decd4c835f36e82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DECD4C835F36E82A,
        GROUP_NAME,
        "count_rust_groupid_artifactid_classifie_decd4c835f36e82a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_decd4c835f36e82a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_decd4c835f36e82a)]
    fn reference_decd4c835f36e82a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_decd4c835f36e82a"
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
                criterion::BenchmarkId::new(NATIVE_1C0AC17FCFF407BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c0ac17fcff407bf(regime);
                    bencher.iter(|| native_1c0ac17fcff407bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C0AC17FCFF407BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c0ac17fcff407bf(regime);
                    bencher.iter(|| rust_1c0ac17fcff407bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C0AC17FCFF407BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c0ac17fcff407bf(regime);
                    bencher.iter(|| reference_1c0ac17fcff407bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F78C2A03EE9AF952.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f78c2a03ee9af952(regime);
                    bencher.iter(|| native_f78c2a03ee9af952(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F78C2A03EE9AF952.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f78c2a03ee9af952(regime);
                    bencher.iter(|| rust_f78c2a03ee9af952(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F78C2A03EE9AF952.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f78c2a03ee9af952(regime);
                    bencher.iter(|| reference_f78c2a03ee9af952(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C37A18E3240E218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c37a18e3240e218(regime);
                    bencher.iter(|| native_5c37a18e3240e218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C37A18E3240E218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c37a18e3240e218(regime);
                    bencher.iter(|| rust_5c37a18e3240e218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C37A18E3240E218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c37a18e3240e218(regime);
                    bencher.iter(|| reference_5c37a18e3240e218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB55A1337014CF67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db55a1337014cf67(regime);
                    bencher.iter(|| native_db55a1337014cf67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB55A1337014CF67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db55a1337014cf67(regime);
                    bencher.iter(|| rust_db55a1337014cf67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB55A1337014CF67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db55a1337014cf67(regime);
                    bencher.iter(|| reference_db55a1337014cf67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB3BC0D688BCA3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db3bc0d688bca3b7(regime);
                    bencher.iter(|| native_db3bc0d688bca3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB3BC0D688BCA3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db3bc0d688bca3b7(regime);
                    bencher.iter(|| rust_db3bc0d688bca3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB3BC0D688BCA3B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db3bc0d688bca3b7(regime);
                    bencher.iter(|| reference_db3bc0d688bca3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F34069869780D6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f34069869780d6cc(regime);
                    bencher.iter(|| native_f34069869780d6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F34069869780D6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f34069869780d6cc(regime);
                    bencher.iter(|| rust_f34069869780d6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F34069869780D6CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f34069869780d6cc(regime);
                    bencher.iter(|| reference_f34069869780d6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70B0DE3E3DFA6515.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70b0de3e3dfa6515(regime);
                    bencher.iter(|| native_70b0de3e3dfa6515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70B0DE3E3DFA6515.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70b0de3e3dfa6515(regime);
                    bencher.iter(|| rust_70b0de3e3dfa6515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70B0DE3E3DFA6515.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70b0de3e3dfa6515(regime);
                    bencher.iter(|| reference_70b0de3e3dfa6515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED48BBC7628B0D2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed48bbc7628b0d2d(regime);
                    bencher.iter(|| native_ed48bbc7628b0d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED48BBC7628B0D2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed48bbc7628b0d2d(regime);
                    bencher.iter(|| rust_ed48bbc7628b0d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED48BBC7628B0D2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed48bbc7628b0d2d(regime);
                    bencher.iter(|| reference_ed48bbc7628b0d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_386F8EF69D1D050B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_386f8ef69d1d050b(regime);
                    bencher.iter(|| native_386f8ef69d1d050b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_386F8EF69D1D050B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_386f8ef69d1d050b(regime);
                    bencher.iter(|| rust_386f8ef69d1d050b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_386F8EF69D1D050B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_386f8ef69d1d050b(regime);
                    bencher.iter(|| reference_386f8ef69d1d050b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0578C38C2B5ACB20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0578c38c2b5acb20(regime);
                    bencher.iter(|| native_0578c38c2b5acb20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0578C38C2B5ACB20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0578c38c2b5acb20(regime);
                    bencher.iter(|| rust_0578c38c2b5acb20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0578C38C2B5ACB20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0578c38c2b5acb20(regime);
                    bencher.iter(|| reference_0578c38c2b5acb20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9A885DED57430EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9a885ded57430ea(regime);
                    bencher.iter(|| native_b9a885ded57430ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9A885DED57430EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9a885ded57430ea(regime);
                    bencher.iter(|| rust_b9a885ded57430ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9A885DED57430EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9a885ded57430ea(regime);
                    bencher.iter(|| reference_b9a885ded57430ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BA4D26625BB8937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ba4d26625bb8937(regime);
                    bencher.iter(|| native_3ba4d26625bb8937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BA4D26625BB8937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ba4d26625bb8937(regime);
                    bencher.iter(|| rust_3ba4d26625bb8937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BA4D26625BB8937.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ba4d26625bb8937(regime);
                    bencher.iter(|| reference_3ba4d26625bb8937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FEA1EE5248EC66F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fea1ee5248ec66f(regime);
                    bencher.iter(|| native_1fea1ee5248ec66f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FEA1EE5248EC66F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fea1ee5248ec66f(regime);
                    bencher.iter(|| rust_1fea1ee5248ec66f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FEA1EE5248EC66F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fea1ee5248ec66f(regime);
                    bencher.iter(|| reference_1fea1ee5248ec66f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B75E6C5AF2E50EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b75e6c5af2e50eb9(regime);
                    bencher.iter(|| native_b75e6c5af2e50eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B75E6C5AF2E50EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b75e6c5af2e50eb9(regime);
                    bencher.iter(|| rust_b75e6c5af2e50eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B75E6C5AF2E50EB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b75e6c5af2e50eb9(regime);
                    bencher.iter(|| reference_b75e6c5af2e50eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79099A60B06A5F97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79099a60b06a5f97(regime);
                    bencher.iter(|| native_79099a60b06a5f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79099A60B06A5F97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79099a60b06a5f97(regime);
                    bencher.iter(|| rust_79099a60b06a5f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79099A60B06A5F97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79099a60b06a5f97(regime);
                    bencher.iter(|| reference_79099a60b06a5f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80BA74E85641D6BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80ba74e85641d6bd(regime);
                    bencher.iter(|| native_80ba74e85641d6bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80BA74E85641D6BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ba74e85641d6bd(regime);
                    bencher.iter(|| rust_80ba74e85641d6bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80BA74E85641D6BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ba74e85641d6bd(regime);
                    bencher.iter(|| reference_80ba74e85641d6bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEC1ACEBAB5CDE35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eec1acebab5cde35(regime);
                    bencher.iter(|| native_eec1acebab5cde35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEC1ACEBAB5CDE35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eec1acebab5cde35(regime);
                    bencher.iter(|| rust_eec1acebab5cde35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEC1ACEBAB5CDE35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eec1acebab5cde35(regime);
                    bencher.iter(|| reference_eec1acebab5cde35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A523A37359B7F89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a523a37359b7f89(regime);
                    bencher.iter(|| native_6a523a37359b7f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A523A37359B7F89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a523a37359b7f89(regime);
                    bencher.iter(|| rust_6a523a37359b7f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A523A37359B7F89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a523a37359b7f89(regime);
                    bencher.iter(|| reference_6a523a37359b7f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F3D6BA0BAFD57FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f3d6ba0bafd57fd(regime);
                    bencher.iter(|| native_9f3d6ba0bafd57fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F3D6BA0BAFD57FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f3d6ba0bafd57fd(regime);
                    bencher.iter(|| rust_9f3d6ba0bafd57fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F3D6BA0BAFD57FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f3d6ba0bafd57fd(regime);
                    bencher.iter(|| reference_9f3d6ba0bafd57fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C9EEF2A0B1FC4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c9eef2a0b1fc4e5(regime);
                    bencher.iter(|| native_5c9eef2a0b1fc4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C9EEF2A0B1FC4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c9eef2a0b1fc4e5(regime);
                    bencher.iter(|| rust_5c9eef2a0b1fc4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C9EEF2A0B1FC4E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c9eef2a0b1fc4e5(regime);
                    bencher.iter(|| reference_5c9eef2a0b1fc4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7862244E5265EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7862244e5265eb9(regime);
                    bencher.iter(|| native_a7862244e5265eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7862244E5265EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7862244e5265eb9(regime);
                    bencher.iter(|| rust_a7862244e5265eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7862244E5265EB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7862244e5265eb9(regime);
                    bencher.iter(|| reference_a7862244e5265eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD62739E53270C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd62739e53270c7b(regime);
                    bencher.iter(|| native_cd62739e53270c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD62739E53270C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd62739e53270c7b(regime);
                    bencher.iter(|| rust_cd62739e53270c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD62739E53270C7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd62739e53270c7b(regime);
                    bencher.iter(|| reference_cd62739e53270c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F39F0F2270CFCBD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f39f0f2270cfcbd2(regime);
                    bencher.iter(|| native_f39f0f2270cfcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F39F0F2270CFCBD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f39f0f2270cfcbd2(regime);
                    bencher.iter(|| rust_f39f0f2270cfcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F39F0F2270CFCBD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f39f0f2270cfcbd2(regime);
                    bencher.iter(|| reference_f39f0f2270cfcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7965E63E36CEFE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7965e63e36cefe8(regime);
                    bencher.iter(|| native_d7965e63e36cefe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7965E63E36CEFE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7965e63e36cefe8(regime);
                    bencher.iter(|| rust_d7965e63e36cefe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7965E63E36CEFE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7965e63e36cefe8(regime);
                    bencher.iter(|| reference_d7965e63e36cefe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7B1D973E7B91BF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7b1d973e7b91bf7(regime);
                    bencher.iter(|| native_b7b1d973e7b91bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7B1D973E7B91BF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7b1d973e7b91bf7(regime);
                    bencher.iter(|| rust_b7b1d973e7b91bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7B1D973E7B91BF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7b1d973e7b91bf7(regime);
                    bencher.iter(|| reference_b7b1d973e7b91bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05AEED21EFFD7337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05aeed21effd7337(regime);
                    bencher.iter(|| native_05aeed21effd7337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05AEED21EFFD7337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05aeed21effd7337(regime);
                    bencher.iter(|| rust_05aeed21effd7337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05AEED21EFFD7337.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05aeed21effd7337(regime);
                    bencher.iter(|| reference_05aeed21effd7337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AE84DD6B25A0A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ae84dd6b25a0a5b(regime);
                    bencher.iter(|| native_4ae84dd6b25a0a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AE84DD6B25A0A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ae84dd6b25a0a5b(regime);
                    bencher.iter(|| rust_4ae84dd6b25a0a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AE84DD6B25A0A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ae84dd6b25a0a5b(regime);
                    bencher.iter(|| reference_4ae84dd6b25a0a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF233D44FEFFFB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf233d44fefffb8d(regime);
                    bencher.iter(|| native_bf233d44fefffb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF233D44FEFFFB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf233d44fefffb8d(regime);
                    bencher.iter(|| rust_bf233d44fefffb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF233D44FEFFFB8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf233d44fefffb8d(regime);
                    bencher.iter(|| reference_bf233d44fefffb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DB8CB8F983557A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3db8cb8f983557a6(regime);
                    bencher.iter(|| native_3db8cb8f983557a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB8CB8F983557A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db8cb8f983557a6(regime);
                    bencher.iter(|| rust_3db8cb8f983557a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB8CB8F983557A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db8cb8f983557a6(regime);
                    bencher.iter(|| reference_3db8cb8f983557a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77FA56AB70257903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77fa56ab70257903(regime);
                    bencher.iter(|| native_77fa56ab70257903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77FA56AB70257903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77fa56ab70257903(regime);
                    bencher.iter(|| rust_77fa56ab70257903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77FA56AB70257903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77fa56ab70257903(regime);
                    bencher.iter(|| reference_77fa56ab70257903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_730EEB3C2E5735E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_730eeb3c2e5735e0(regime);
                    bencher.iter(|| native_730eeb3c2e5735e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_730EEB3C2E5735E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_730eeb3c2e5735e0(regime);
                    bencher.iter(|| rust_730eeb3c2e5735e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_730EEB3C2E5735E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_730eeb3c2e5735e0(regime);
                    bencher.iter(|| reference_730eeb3c2e5735e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DECD4C835F36E82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_decd4c835f36e82a(regime);
                    bencher.iter(|| native_decd4c835f36e82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DECD4C835F36E82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_decd4c835f36e82a(regime);
                    bencher.iter(|| rust_decd4c835f36e82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DECD4C835F36E82A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_decd4c835f36e82a(regime);
                    bencher.iter(|| reference_decd4c835f36e82a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1C0AC17FCFF407BF , RUST_1C0AC17FCFF407BF , REFERENCE_1C0AC17FCFF407BF , NATIVE_F78C2A03EE9AF952 , RUST_F78C2A03EE9AF952 , REFERENCE_F78C2A03EE9AF952 , NATIVE_5C37A18E3240E218 , RUST_5C37A18E3240E218 , REFERENCE_5C37A18E3240E218 , NATIVE_DB55A1337014CF67 , RUST_DB55A1337014CF67 , REFERENCE_DB55A1337014CF67 , NATIVE_DB3BC0D688BCA3B7 , RUST_DB3BC0D688BCA3B7 , REFERENCE_DB3BC0D688BCA3B7 , NATIVE_F34069869780D6CC , RUST_F34069869780D6CC , REFERENCE_F34069869780D6CC , NATIVE_70B0DE3E3DFA6515 , RUST_70B0DE3E3DFA6515 , REFERENCE_70B0DE3E3DFA6515 , NATIVE_ED48BBC7628B0D2D , RUST_ED48BBC7628B0D2D , REFERENCE_ED48BBC7628B0D2D , NATIVE_386F8EF69D1D050B , RUST_386F8EF69D1D050B , REFERENCE_386F8EF69D1D050B , NATIVE_0578C38C2B5ACB20 , RUST_0578C38C2B5ACB20 , REFERENCE_0578C38C2B5ACB20 , NATIVE_B9A885DED57430EA , RUST_B9A885DED57430EA , REFERENCE_B9A885DED57430EA , NATIVE_3BA4D26625BB8937 , RUST_3BA4D26625BB8937 , REFERENCE_3BA4D26625BB8937 , NATIVE_1FEA1EE5248EC66F , RUST_1FEA1EE5248EC66F , REFERENCE_1FEA1EE5248EC66F , NATIVE_B75E6C5AF2E50EB9 , RUST_B75E6C5AF2E50EB9 , REFERENCE_B75E6C5AF2E50EB9 , NATIVE_79099A60B06A5F97 , RUST_79099A60B06A5F97 , REFERENCE_79099A60B06A5F97 , NATIVE_80BA74E85641D6BD , RUST_80BA74E85641D6BD , REFERENCE_80BA74E85641D6BD , NATIVE_EEC1ACEBAB5CDE35 , RUST_EEC1ACEBAB5CDE35 , REFERENCE_EEC1ACEBAB5CDE35 , NATIVE_6A523A37359B7F89 , RUST_6A523A37359B7F89 , REFERENCE_6A523A37359B7F89 , NATIVE_9F3D6BA0BAFD57FD , RUST_9F3D6BA0BAFD57FD , REFERENCE_9F3D6BA0BAFD57FD , NATIVE_5C9EEF2A0B1FC4E5 , RUST_5C9EEF2A0B1FC4E5 , REFERENCE_5C9EEF2A0B1FC4E5 , NATIVE_A7862244E5265EB9 , RUST_A7862244E5265EB9 , REFERENCE_A7862244E5265EB9 , NATIVE_CD62739E53270C7B , RUST_CD62739E53270C7B , REFERENCE_CD62739E53270C7B , NATIVE_F39F0F2270CFCBD2 , RUST_F39F0F2270CFCBD2 , REFERENCE_F39F0F2270CFCBD2 , NATIVE_D7965E63E36CEFE8 , RUST_D7965E63E36CEFE8 , REFERENCE_D7965E63E36CEFE8 , NATIVE_B7B1D973E7B91BF7 , RUST_B7B1D973E7B91BF7 , REFERENCE_B7B1D973E7B91BF7 , NATIVE_05AEED21EFFD7337 , RUST_05AEED21EFFD7337 , REFERENCE_05AEED21EFFD7337 , NATIVE_4AE84DD6B25A0A5B , RUST_4AE84DD6B25A0A5B , REFERENCE_4AE84DD6B25A0A5B , NATIVE_BF233D44FEFFFB8D , RUST_BF233D44FEFFFB8D , REFERENCE_BF233D44FEFFFB8D , NATIVE_3DB8CB8F983557A6 , RUST_3DB8CB8F983557A6 , REFERENCE_3DB8CB8F983557A6 , NATIVE_77FA56AB70257903 , RUST_77FA56AB70257903 , REFERENCE_77FA56AB70257903 , NATIVE_730EEB3C2E5735E0 , RUST_730EEB3C2E5735E0 , REFERENCE_730EEB3C2E5735E0 , NATIVE_DECD4C835F36E82A , RUST_DECD4C835F36E82A , REFERENCE_DECD4C835F36E82A] , } , } ,);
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
