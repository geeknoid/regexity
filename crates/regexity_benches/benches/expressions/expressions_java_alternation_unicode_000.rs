//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_unicode_000";
regexity::regex!(
    Native0,
    "(%[a-fA-F0-9]{0,2}|[^:/?#@!$&'()*+,;=a-zA-Z0-9\\-._~])",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(%[a-fA-F0-9]{0,2}|[^:/?#@!$&'()*+,;=a-zA-Z0-9\\-._~])",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\s|\u{8}|\\(|\\))", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\s|\u{8}|\\(|\\))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "([^;]+);range=([0-9]+)-([0-9]+|\\*)",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([^;]+);range=([0-9]+)-([0-9]+|\\*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec).*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?i)(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec).*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "([^\"']\\S*|\".+?\"|'.+?')\\s*", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "([^\"']\\S*|\".+?\"|'.+?')\\s*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(container_[^_]+|appattempt)_(\\d+_\\d+).*?memory:(\\d+),\\svCores:(\\d+)",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(container_[^_]+|appattempt)_(\\d+_\\d+).*?memory:(\\d+),\\svCores:(\\d+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(EXIT|QUIT)\\s*;?", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(EXIT|QUIT)\\s*;?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(get|is)\\p{Lu}.*", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(get|is)\\p{Lu}.*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?<key>priority|title|summary|tileVisible|levelOffset)=(\\\"(?<valueString>[^\\\"]*)\\\"|(?<valueInt>[\\d]*))",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?<key>priority|title|summary|tileVisible|levelOffset)=(\\\"(?<valueString>[^\\\"]*)\\\"|(?<valueInt>[\\d]*))",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(zero|one|two|few|many|other):((' '|[^ ])+)[ ]*",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(zero|one|two|few|many|other):((' '|[^ ])+)[ ]*",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\\\n|\\\\r|\\\\t)+(at\\s+)", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\\\n|\\\\r|\\\\t)+(at\\s+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "-+BEGIN\\s+.*PRIVATE\\s+KEY[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*PRIVATE\\s+KEY[^-]*-+",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "-+BEGIN\\s+.*PRIVATE\\s+KEY[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*PRIVATE\\s+KEY[^-]*-+",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "-+BEGIN\\s+.*CERTIFICATE[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*CERTIFICATE[^-]*-+",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "-+BEGIN\\s+.*CERTIFICATE[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*CERTIFICATE[^-]*-+",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "-+BEGIN\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "-+BEGIN\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "-+END\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "-+END\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "-+BEGIN\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "-+BEGIN\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "-+END\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "-+END\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\s*(new|deleted)\\s+file\\s+mode\\s*(\\d*)\\s*",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\s*(new|deleted)\\s+file\\s+mode\\s*(\\d*)\\s*",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s*(strict|lax)\\s+\\$.*", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s*(strict|lax)\\s+\\$.*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\s*[TILFDXSCBilfdxscb]?(\\[[\\S\\s]*\\]|\\([\\S\\s]*\\)|\\{[\\S\\s]*\\}|\"[\\S\\s]*\")\\s*",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\s*[TILFDXSCBilfdxscb]?(\\[[\\S\\s]*\\]|\\([\\S\\s]*\\)|\\{[\\S\\s]*\\}|\"[\\S\\s]*\")\\s*",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?i).*SameSite=(Strict|Lax|None).*",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?i).*SameSite=(Strict|Lax|None).*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    ".*:(maven-docgen|roaster-api|roaster-jdt|velocity-engine-core|commons-lang3|asm|logback-classic|slf4j-simple|domtrip-core|domtrip-maven):.*",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    ".*:(maven-docgen|roaster-api|roaster-jdt|velocity-engine-core|commons-lang3|asm|logback-classic|slf4j-simple|domtrip-core|domtrip-maven):.*",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^/]*\\.(?:parquet|csv)", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^/]*\\.(?:parquet|csv)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\s*(?:(?:any|none)\\(\\)|[()!|&]|[^\\s()!|&]+)",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\s*(?:(?:any|none)\\(\\)|[()!|&]|[^\\s()!|&]+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[*([BCDFIJSZ]|L[^;]*;)", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[*([BCDFIJSZ]|L[^;]*;)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    " *(?:ref:)? */?((?:refs/heads/|refs/remotes/)?\\S+)\\s*",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    " *(?:ref:)? */?((?:refs/heads/|refs/remotes/)?\\S+)\\s*",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[\t]*at [[_a-zA-Z0-9/]+\\.]+[_a-zA-Z$0-9/]+\\.[a-zA-Z0-9_/]+\\([A-Za-z0-9_/]+\\.(java|kt):[\\d]+\\)+[ [~]*\\[[a-zA-Z0-9\\.\\:/]\\]]*",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[\t]*at [[_a-zA-Z0-9/]+\\.]+[_a-zA-Z$0-9/]+\\.[a-zA-Z0-9_/]+\\([A-Za-z0-9_/]+\\.(java|kt):[\\d]+\\)+[ [~]*\\[[a-zA-Z0-9\\.\\:/]\\]]*",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<(?<tag>[A-Za-z0-9]+)(\\s|>)", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<(?<tag>[A-Za-z0-9]+)(\\s|>)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\$((\\{\\w+\\})|(\\w+))", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\$((\\{\\w+\\})|(\\w+))", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "- waiting (on|to lock) <(.+)>", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "- waiting (on|to lock) <(.+)>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "@return\\s+(\\S+) (iff?|when|in case of|in the case of) ",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "@return\\s+(\\S+) (iff?|when|in case of|in the case of) ",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "@return\\s+(?:the )?(\\S+) (that |describing |containing |of |with |whose |which )",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "@return\\s+(?:the )?(\\S+) (that |describing |containing |of |with |whose |which )",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 521usize,
        id: "0cc9d66e8ae16f5e",
        pattern: "(%[a-fA-F0-9]{0,2}|[^:/?#@!$&'()*+,;=a-zA-Z0-9\\-._~])",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/util/Escaping.java",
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
        index: 2839usize,
        id: "3cd354db1a774564",
        pattern: "(\\s|\u{8}|\\(|\\))",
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
        index: 2496usize,
        id: "5cf52608fbbf7912",
        pattern: "([^;]+);range=([0-9]+)-([0-9]+|\\*)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/federation/ldap/src/main/java/org/keycloak/storage/ldap/idm/store/ldap/LDAPIdentityStore.java",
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
        index: 1467usize,
        id: "cc9d550c22ee9bc1",
        pattern: "(?i)(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec).*",
        engine: "Java Pattern",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/Cookie.kt",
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
        index: 2461usize,
        id: "ae67c4c8e2ed8729",
        pattern: "([^\"']\\S*|\".+?\"|'.+?')\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime-web/src/main/java/org/apache/flink/runtime/webmonitor/handlers/utils/JarHandlerUtils.java",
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
        index: 3031usize,
        id: "57b0eaa7086c3458",
        pattern: "(container_[^_]+|appattempt)_(\\d+_\\d+).*?memory:(\\d+),\\svCores:(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-resourceestimator/src/main/java/org/apache/hadoop/resourceestimator/translator/impl/RmSingleLineParser.java",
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
        index: 1924usize,
        id: "20a71ba5d37dda4c",
        pattern: "(EXIT|QUIT)\\s*;?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/parse/QuitOperationParseStrategy.java",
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
        index: 3064usize,
        id: "a0f3d2ec35849e4b",
        pattern: "(get|is)\\p{Lu}.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/its/core-it-support/core-it-plugins/maven-it-plugin-expression/src/main/java/org/apache/maven/plugin/coreit/PropertyUtil.java",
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
        index: 1335usize,
        id: "512f00c0d05fec6b",
        pattern: "(?<key>priority|title|summary|tileVisible|levelOffset)=(\\\"(?<valueString>[^\\\"]*)\\\"|(?<valueInt>[\\d]*))",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/docs/maven-plugin/src/main/java/org/keycloak/guides/maven/GuideParser.java",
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
        index: 3248usize,
        id: "355b194fac121736",
        pattern: "(zero|one|two|few|many|other):((' '|[^ ])+)[ ]*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/text/CompactNumberFormat.java",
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
        index: 2705usize,
        id: "54be87a51652476b",
        pattern: "(\\\\n|\\\\r|\\\\t)+(at\\s+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 3314usize,
        id: "c75f1fa5b972e5c4",
        pattern: "-+BEGIN\\s+.*PRIVATE\\s+KEY[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*PRIVATE\\s+KEY[^-]*-+",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/security/PEMReader.java",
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
        index: 3313usize,
        id: "cae80d12da96a966",
        pattern: "-+BEGIN\\s+.*CERTIFICATE[^-]*-+(?:\\s|\\r|\\n)+([a-z0-9+/=\\r\\n]+)-+END\\s+.*CERTIFICATE[^-]*-+",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/security/PEMReader.java",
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
        index: 3316usize,
        id: "6984bb059c56a0b5",
        pattern: "-+BEGIN\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/PemReader.java",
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
        index: 3318usize,
        id: "fc4666da9a65623e",
        pattern: "-+END\\s[^-\\r\\n]*PRIVATE\\s+KEY[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/PemReader.java",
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
        index: 3315usize,
        id: "dcd367208e1d4c68",
        pattern: "-+BEGIN\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)+",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/PemReader.java",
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
        index: 3317usize,
        id: "9eee1aacbb0d6fa7",
        pattern: "-+END\\s[^-\\r\\n]*CERTIFICATE[^-\\r\\n]*-+(?:\\s|\\r|\\n)*",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/PemReader.java",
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
        index: 8215usize,
        id: "b19c59c807691a7c",
        pattern: "\\s*(new|deleted)\\s+file\\s+mode\\s*(\\d*)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/GitPatchParser.java",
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
        index: 8216usize,
        id: "57e164a53753aa89",
        pattern: "\\s*(strict|lax)\\s+\\$.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-common/src/main/java/org/apache/flink/table/types/inference/strategies/JsonPathInputTypeStrategy.java",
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
        index: 8243usize,
        id: "66d778386b11c772",
        pattern: "\\s*[TILFDXSCBilfdxscb]?(\\[[\\S\\s]*\\]|\\([\\S\\s]*\\)|\\{[\\S\\s]*\\}|\"[\\S\\s]*\")\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-embedder/src/main/java/org/apache/maven/cli/props/MavenProperties.java",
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
        index: 1472usize,
        id: "11087a3f4586007b",
        pattern: "(?i).*SameSite=(Strict|Lax|None).*",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/http/client/reactive/JdkResponseCookieParser.java",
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
        index: 3445usize,
        id: "06fd85e5195268b5",
        pattern: ".*:(maven-docgen|roaster-api|roaster-jdt|velocity-engine-core|commons-lang3|asm|logback-classic|slf4j-simple|domtrip-core|domtrip-maven):.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 5895usize,
        id: "9e0ce902c5c6c44e",
        pattern: "[^/]*\\.(?:parquet|csv)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql-datasource-gcs/src/javaRestTest/java/org/elasticsearch/xpack/esql/qa/gcs/GcsGlobDiscoveryIT.java",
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
        index: 8182usize,
        id: "2e3b6b2eb629ed59",
        pattern: "\\s*(?:(?:any|none)\\(\\)|[()!|&]|[^\\s()!|&]+)",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-launcher/src/main/java/org/junit/platform/launcher/tagexpression/Tokenizer.java",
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
        index: 7369usize,
        id: "d89ea996f9ee63d4",
        pattern: "\\[*([BCDFIJSZ]|L[^;]*;)",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/visitclass/PreorderVisitor.java",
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
        index: 132usize,
        id: "3a2c879e7eadf0b2",
        pattern: " *(?:ref:)? */?((?:refs/heads/|refs/remotes/)?\\S+)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/repo/GitRefUtil.java",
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
        index: 5278usize,
        id: "32cfd2f2661292bc",
        pattern: "[\t]*at [[_a-zA-Z0-9/]+\\.]+[_a-zA-Z$0-9/]+\\.[a-zA-Z0-9_/]+\\([A-Za-z0-9_/]+\\.(java|kt):[\\d]+\\)+[ [~]*\\[[a-zA-Z0-9\\.\\:/]\\]]*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/unscramble/src/com/intellij/unscramble/UnscrambleListener.java",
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
        index: 4245usize,
        id: "b57f8f3de3a657a6",
        pattern: "<(?<tag>[A-Za-z0-9]+)(\\s|>)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.javadoc/share/classes/jdk/javadoc/internal/html/RawHtml.java",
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
        index: 6242usize,
        id: "f6be0b0417db8728",
        pattern: "\\$((\\{\\w+\\})|(\\w+))",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/viewfs/RegexMountPoint.java",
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
        index: 3294usize,
        id: "023577d1213f9edf",
        pattern: "- waiting (on|to lock) <(.+)>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 4576usize,
        id: "44fe8f37054223d4",
        pattern: "@return\\s+(\\S+) (iff?|when|in case of|in the case of) ",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/MismatchedJavadocCodeInspection.java",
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
        index: 4575usize,
        id: "63884552616d36f0",
        pattern: "@return\\s+(?:the )?(\\S+) (that |describing |containing |of |with |whose |which )",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/MismatchedJavadocCodeInspection.java",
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
    fn setup_rust_0cc9d66e8ae16f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CC9D66E8AE16F5E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_0cc9d66e8ae16f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cc9d66e8ae16f5e)]
    fn rust_0cc9d66e8ae16f5e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cc9d66e8ae16f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cc9d66e8ae16f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CC9D66E8AE16F5E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_0cc9d66e8ae16f5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cc9d66e8ae16f5e)]
    fn reference_0cc9d66e8ae16f5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cc9d66e8ae16f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cd354db1a774564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3CD354DB1A774564, GROUP_NAME, "count_java_s_3cd354db1a774564")]
    #[bench::empty(args = (0usize), setup = setup_native_3cd354db1a774564)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cd354db1a774564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cd354db1a774564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cd354db1a774564)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cd354db1a774564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cd354db1a774564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cd354db1a774564)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cd354db1a774564)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cd354db1a774564)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cd354db1a774564)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cd354db1a774564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cd354db1a774564)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cd354db1a774564)]
    fn native_3cd354db1a774564(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cd354db1a774564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cd354db1a774564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3CD354DB1A774564, GROUP_NAME, "count_rust_s_3cd354db1a774564")]
    #[bench::empty(args = (0usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cd354db1a774564)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cd354db1a774564)]
    fn rust_3cd354db1a774564(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cd354db1a774564"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cd354db1a774564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CD354DB1A774564,
        GROUP_NAME,
        "count_rust_s_3cd354db1a774564"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cd354db1a774564)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cd354db1a774564)]
    fn reference_3cd354db1a774564(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cd354db1a774564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cf52608fbbf7912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CF52608FBBF7912,
        GROUP_NAME,
        "count_rust_range_0_9_0_5cf52608fbbf7912"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cf52608fbbf7912)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cf52608fbbf7912)]
    fn rust_5cf52608fbbf7912(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cf52608fbbf7912"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cf52608fbbf7912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CF52608FBBF7912,
        GROUP_NAME,
        "count_rust_range_0_9_0_5cf52608fbbf7912"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cf52608fbbf7912)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cf52608fbbf7912)]
    fn reference_5cf52608fbbf7912(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cf52608fbbf7912"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc9d550c22ee9bc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC9D550C22EE9BC1,
        GROUP_NAME,
        "count_java_i_jan_feb_mar_cc9d550c22ee9bc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc9d550c22ee9bc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc9d550c22ee9bc1)]
    fn native_cc9d550c22ee9bc1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc9d550c22ee9bc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc9d550c22ee9bc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC9D550C22EE9BC1,
        GROUP_NAME,
        "count_rust_i_jan_feb_mar_cc9d550c22ee9bc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc9d550c22ee9bc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc9d550c22ee9bc1)]
    fn rust_cc9d550c22ee9bc1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc9d550c22ee9bc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc9d550c22ee9bc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC9D550C22EE9BC1,
        GROUP_NAME,
        "count_rust_i_jan_feb_mar_cc9d550c22ee9bc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc9d550c22ee9bc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc9d550c22ee9bc1)]
    fn reference_cc9d550c22ee9bc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc9d550c22ee9bc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae67c4c8e2ed8729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AE67C4C8E2ED8729, GROUP_NAME, "count_java_s_s_ae67c4c8e2ed8729")]
    #[bench::empty(args = (0usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae67c4c8e2ed8729)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae67c4c8e2ed8729)]
    fn native_ae67c4c8e2ed8729(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae67c4c8e2ed8729"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae67c4c8e2ed8729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE67C4C8E2ED8729, GROUP_NAME, "count_rust_s_s_ae67c4c8e2ed8729")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae67c4c8e2ed8729)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae67c4c8e2ed8729)]
    fn rust_ae67c4c8e2ed8729(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae67c4c8e2ed8729"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae67c4c8e2ed8729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE67C4C8E2ED8729,
        GROUP_NAME,
        "count_rust_s_s_ae67c4c8e2ed8729"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae67c4c8e2ed8729)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae67c4c8e2ed8729)]
    fn reference_ae67c4c8e2ed8729(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae67c4c8e2ed8729"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57b0eaa7086c3458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57B0EAA7086C3458,
        GROUP_NAME,
        "count_java_container_appattempt_d_d_57b0eaa7086c3458"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::space_run(args = (8usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::alternating(args = (10usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57b0eaa7086c3458)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57b0eaa7086c3458)]
    fn native_57b0eaa7086c3458(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57b0eaa7086c3458"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57b0eaa7086c3458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57B0EAA7086C3458,
        GROUP_NAME,
        "count_rust_container_appattempt_d_d_57b0eaa7086c3458"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57b0eaa7086c3458)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57b0eaa7086c3458)]
    fn rust_57b0eaa7086c3458(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57b0eaa7086c3458"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57b0eaa7086c3458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57B0EAA7086C3458,
        GROUP_NAME,
        "count_rust_container_appattempt_d_d_57b0eaa7086c3458"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57b0eaa7086c3458)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57b0eaa7086c3458)]
    fn reference_57b0eaa7086c3458(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57b0eaa7086c3458"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20a71ba5d37dda4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20A71BA5D37DDA4C,
        GROUP_NAME,
        "count_java_exit_quit_s_20a71ba5d37dda4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20a71ba5d37dda4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20a71ba5d37dda4c)]
    fn native_20a71ba5d37dda4c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20a71ba5d37dda4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20a71ba5d37dda4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20A71BA5D37DDA4C,
        GROUP_NAME,
        "count_rust_exit_quit_s_20a71ba5d37dda4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20a71ba5d37dda4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20a71ba5d37dda4c)]
    fn rust_20a71ba5d37dda4c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20a71ba5d37dda4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20a71ba5d37dda4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20A71BA5D37DDA4C,
        GROUP_NAME,
        "count_rust_exit_quit_s_20a71ba5d37dda4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20a71ba5d37dda4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20a71ba5d37dda4c)]
    fn reference_20a71ba5d37dda4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20a71ba5d37dda4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0f3d2ec35849e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0F3D2EC35849E4B,
        GROUP_NAME,
        "count_java_get_is_p_lu_a0f3d2ec35849e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0f3d2ec35849e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0f3d2ec35849e4b)]
    fn native_a0f3d2ec35849e4b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0f3d2ec35849e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0f3d2ec35849e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0F3D2EC35849E4B,
        GROUP_NAME,
        "count_rust_get_is_p_lu_a0f3d2ec35849e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0f3d2ec35849e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0f3d2ec35849e4b)]
    fn rust_a0f3d2ec35849e4b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0f3d2ec35849e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0f3d2ec35849e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0F3D2EC35849E4B,
        GROUP_NAME,
        "count_rust_get_is_p_lu_a0f3d2ec35849e4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0f3d2ec35849e4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0f3d2ec35849e4b)]
    fn reference_a0f3d2ec35849e4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0f3d2ec35849e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_512f00c0d05fec6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_512F00C0D05FEC6B,
        GROUP_NAME,
        "count_java_key_priority_title_summary_512f00c0d05fec6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_512f00c0d05fec6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_512f00c0d05fec6b)]
    fn native_512f00c0d05fec6b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_512f00c0d05fec6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_512f00c0d05fec6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_512F00C0D05FEC6B,
        GROUP_NAME,
        "count_rust_key_priority_title_summary_512f00c0d05fec6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_512f00c0d05fec6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_512f00c0d05fec6b)]
    fn rust_512f00c0d05fec6b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_512f00c0d05fec6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_512f00c0d05fec6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_512F00C0D05FEC6B,
        GROUP_NAME,
        "count_rust_key_priority_title_summary_512f00c0d05fec6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_512f00c0d05fec6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_512f00c0d05fec6b)]
    fn reference_512f00c0d05fec6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_512f00c0d05fec6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_355b194fac121736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_355B194FAC121736,
        GROUP_NAME,
        "count_rust_zero_one_two_few_355b194fac121736"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_355b194fac121736)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_355b194fac121736)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_355b194fac121736)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_355b194fac121736)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_355b194fac121736)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_355b194fac121736)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_355b194fac121736)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_355b194fac121736)]
    #[bench::space_run(args = (8usize), setup = setup_rust_355b194fac121736)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_355b194fac121736)]
    #[bench::alternating(args = (10usize), setup = setup_rust_355b194fac121736)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_355b194fac121736)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_355b194fac121736)]
    fn rust_355b194fac121736(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_355b194fac121736"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_355b194fac121736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_355B194FAC121736,
        GROUP_NAME,
        "count_rust_zero_one_two_few_355b194fac121736"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_355b194fac121736)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_355b194fac121736)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_355b194fac121736)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_355b194fac121736)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_355b194fac121736)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_355b194fac121736)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_355b194fac121736)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_355b194fac121736)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_355b194fac121736)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_355b194fac121736)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_355b194fac121736)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_355b194fac121736)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_355b194fac121736)]
    fn reference_355b194fac121736(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_355b194fac121736"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54be87a51652476b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54BE87A51652476B,
        GROUP_NAME,
        "count_java_n_r_t_at_54be87a51652476b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54be87a51652476b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54be87a51652476b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54be87a51652476b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54be87a51652476b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54be87a51652476b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54be87a51652476b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54be87a51652476b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54be87a51652476b)]
    #[bench::space_run(args = (8usize), setup = setup_native_54be87a51652476b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54be87a51652476b)]
    #[bench::alternating(args = (10usize), setup = setup_native_54be87a51652476b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54be87a51652476b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54be87a51652476b)]
    fn native_54be87a51652476b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54be87a51652476b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54be87a51652476b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54BE87A51652476B,
        GROUP_NAME,
        "count_rust_n_r_t_at_54be87a51652476b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54be87a51652476b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54be87a51652476b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54be87a51652476b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54be87a51652476b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54be87a51652476b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54be87a51652476b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54be87a51652476b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54be87a51652476b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54be87a51652476b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54be87a51652476b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54be87a51652476b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54be87a51652476b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54be87a51652476b)]
    fn rust_54be87a51652476b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54be87a51652476b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54be87a51652476b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54BE87A51652476B,
        GROUP_NAME,
        "count_rust_n_r_t_at_54be87a51652476b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54be87a51652476b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54be87a51652476b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54be87a51652476b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54be87a51652476b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54be87a51652476b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54be87a51652476b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54be87a51652476b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54be87a51652476b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54be87a51652476b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54be87a51652476b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54be87a51652476b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54be87a51652476b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54be87a51652476b)]
    fn reference_54be87a51652476b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54be87a51652476b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c75f1fa5b972e5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C75F1FA5B972E5C4,
        GROUP_NAME,
        "count_java_begin_s_private_s_c75f1fa5b972e5c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c75f1fa5b972e5c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c75f1fa5b972e5c4)]
    fn native_c75f1fa5b972e5c4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c75f1fa5b972e5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c75f1fa5b972e5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C75F1FA5B972E5C4,
        GROUP_NAME,
        "count_rust_begin_s_private_s_c75f1fa5b972e5c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c75f1fa5b972e5c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c75f1fa5b972e5c4)]
    fn rust_c75f1fa5b972e5c4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c75f1fa5b972e5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c75f1fa5b972e5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C75F1FA5B972E5C4,
        GROUP_NAME,
        "count_rust_begin_s_private_s_c75f1fa5b972e5c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c75f1fa5b972e5c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c75f1fa5b972e5c4)]
    fn reference_c75f1fa5b972e5c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c75f1fa5b972e5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cae80d12da96a966(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAE80D12DA96A966,
        GROUP_NAME,
        "count_java_begin_s_certificate_s_cae80d12da96a966"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cae80d12da96a966)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cae80d12da96a966)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cae80d12da96a966)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cae80d12da96a966)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cae80d12da96a966)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cae80d12da96a966)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cae80d12da96a966)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cae80d12da96a966)]
    #[bench::space_run(args = (8usize), setup = setup_native_cae80d12da96a966)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cae80d12da96a966)]
    #[bench::alternating(args = (10usize), setup = setup_native_cae80d12da96a966)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cae80d12da96a966)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cae80d12da96a966)]
    fn native_cae80d12da96a966(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cae80d12da96a966"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cae80d12da96a966(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAE80D12DA96A966,
        GROUP_NAME,
        "count_rust_begin_s_certificate_s_cae80d12da96a966"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cae80d12da96a966)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cae80d12da96a966)]
    fn rust_cae80d12da96a966(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cae80d12da96a966"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cae80d12da96a966(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAE80D12DA96A966,
        GROUP_NAME,
        "count_rust_begin_s_certificate_s_cae80d12da96a966"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cae80d12da96a966)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cae80d12da96a966)]
    fn reference_cae80d12da96a966(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cae80d12da96a966"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6984bb059c56a0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6984BB059C56A0B5,
        GROUP_NAME,
        "count_java_begin_s_r_n_6984bb059c56a0b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6984bb059c56a0b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6984bb059c56a0b5)]
    fn native_6984bb059c56a0b5(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6984bb059c56a0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6984bb059c56a0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6984BB059C56A0B5,
        GROUP_NAME,
        "count_rust_begin_s_r_n_6984bb059c56a0b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6984bb059c56a0b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6984bb059c56a0b5)]
    fn rust_6984bb059c56a0b5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6984bb059c56a0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6984bb059c56a0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6984BB059C56A0B5,
        GROUP_NAME,
        "count_rust_begin_s_r_n_6984bb059c56a0b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6984bb059c56a0b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6984bb059c56a0b5)]
    fn reference_6984bb059c56a0b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6984bb059c56a0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc4666da9a65623e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC4666DA9A65623E,
        GROUP_NAME,
        "count_java_end_s_r_n_fc4666da9a65623e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc4666da9a65623e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc4666da9a65623e)]
    fn native_fc4666da9a65623e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc4666da9a65623e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc4666da9a65623e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC4666DA9A65623E,
        GROUP_NAME,
        "count_rust_end_s_r_n_fc4666da9a65623e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc4666da9a65623e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc4666da9a65623e)]
    fn rust_fc4666da9a65623e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc4666da9a65623e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc4666da9a65623e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC4666DA9A65623E,
        GROUP_NAME,
        "count_rust_end_s_r_n_fc4666da9a65623e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc4666da9a65623e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc4666da9a65623e)]
    fn reference_fc4666da9a65623e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc4666da9a65623e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcd367208e1d4c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCD367208E1D4C68,
        GROUP_NAME,
        "count_java_begin_s_r_n_dcd367208e1d4c68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcd367208e1d4c68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcd367208e1d4c68)]
    fn native_dcd367208e1d4c68(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcd367208e1d4c68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd367208e1d4c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD367208E1D4C68,
        GROUP_NAME,
        "count_rust_begin_s_r_n_dcd367208e1d4c68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd367208e1d4c68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd367208e1d4c68)]
    fn rust_dcd367208e1d4c68(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd367208e1d4c68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd367208e1d4c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD367208E1D4C68,
        GROUP_NAME,
        "count_rust_begin_s_r_n_dcd367208e1d4c68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd367208e1d4c68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd367208e1d4c68)]
    fn reference_dcd367208e1d4c68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd367208e1d4c68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9eee1aacbb0d6fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EEE1AACBB0D6FA7,
        GROUP_NAME,
        "count_java_end_s_r_n_9eee1aacbb0d6fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9eee1aacbb0d6fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9eee1aacbb0d6fa7)]
    fn native_9eee1aacbb0d6fa7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9eee1aacbb0d6fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9eee1aacbb0d6fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EEE1AACBB0D6FA7,
        GROUP_NAME,
        "count_rust_end_s_r_n_9eee1aacbb0d6fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9eee1aacbb0d6fa7)]
    fn rust_9eee1aacbb0d6fa7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9eee1aacbb0d6fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9eee1aacbb0d6fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EEE1AACBB0D6FA7,
        GROUP_NAME,
        "count_rust_end_s_r_n_9eee1aacbb0d6fa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9eee1aacbb0d6fa7)]
    fn reference_9eee1aacbb0d6fa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9eee1aacbb0d6fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b19c59c807691a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B19C59C807691A7C,
        GROUP_NAME,
        "count_java_s_new_deleted_s_b19c59c807691a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b19c59c807691a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b19c59c807691a7c)]
    fn native_b19c59c807691a7c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b19c59c807691a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b19c59c807691a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B19C59C807691A7C,
        GROUP_NAME,
        "count_rust_s_new_deleted_s_b19c59c807691a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b19c59c807691a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b19c59c807691a7c)]
    fn rust_b19c59c807691a7c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b19c59c807691a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b19c59c807691a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B19C59C807691A7C,
        GROUP_NAME,
        "count_rust_s_new_deleted_s_b19c59c807691a7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b19c59c807691a7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b19c59c807691a7c)]
    fn reference_b19c59c807691a7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b19c59c807691a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57e164a53753aa89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57E164A53753AA89,
        GROUP_NAME,
        "count_java_s_strict_lax_s_57e164a53753aa89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57e164a53753aa89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57e164a53753aa89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57e164a53753aa89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57e164a53753aa89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57e164a53753aa89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57e164a53753aa89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57e164a53753aa89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57e164a53753aa89)]
    #[bench::space_run(args = (8usize), setup = setup_native_57e164a53753aa89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57e164a53753aa89)]
    #[bench::alternating(args = (10usize), setup = setup_native_57e164a53753aa89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57e164a53753aa89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57e164a53753aa89)]
    fn native_57e164a53753aa89(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57e164a53753aa89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57e164a53753aa89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57E164A53753AA89,
        GROUP_NAME,
        "count_rust_s_strict_lax_s_57e164a53753aa89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57e164a53753aa89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57e164a53753aa89)]
    fn rust_57e164a53753aa89(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57e164a53753aa89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57e164a53753aa89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57E164A53753AA89,
        GROUP_NAME,
        "count_rust_s_strict_lax_s_57e164a53753aa89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57e164a53753aa89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57e164a53753aa89)]
    fn reference_57e164a53753aa89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57e164a53753aa89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66d778386b11c772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66D778386B11C772,
        GROUP_NAME,
        "count_java_s_tilfdxscbilfdxscb_s_s_66d778386b11c772"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66d778386b11c772)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66d778386b11c772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66d778386b11c772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66d778386b11c772)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66d778386b11c772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66d778386b11c772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66d778386b11c772)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66d778386b11c772)]
    #[bench::space_run(args = (8usize), setup = setup_native_66d778386b11c772)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66d778386b11c772)]
    #[bench::alternating(args = (10usize), setup = setup_native_66d778386b11c772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66d778386b11c772)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66d778386b11c772)]
    fn native_66d778386b11c772(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66d778386b11c772"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66d778386b11c772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66D778386B11C772,
        GROUP_NAME,
        "count_rust_s_tilfdxscbilfdxscb_s_s_66d778386b11c772"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66d778386b11c772)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66d778386b11c772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66d778386b11c772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66d778386b11c772)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66d778386b11c772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66d778386b11c772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66d778386b11c772)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66d778386b11c772)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66d778386b11c772)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66d778386b11c772)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66d778386b11c772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66d778386b11c772)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66d778386b11c772)]
    fn rust_66d778386b11c772(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66d778386b11c772"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66d778386b11c772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66D778386B11C772,
        GROUP_NAME,
        "count_rust_s_tilfdxscbilfdxscb_s_s_66d778386b11c772"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66d778386b11c772)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66d778386b11c772)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66d778386b11c772)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66d778386b11c772)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66d778386b11c772)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66d778386b11c772)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66d778386b11c772)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66d778386b11c772)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66d778386b11c772)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66d778386b11c772)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66d778386b11c772)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66d778386b11c772)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66d778386b11c772)]
    fn reference_66d778386b11c772(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66d778386b11c772"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11087a3f4586007b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11087A3F4586007B,
        GROUP_NAME,
        "count_java_i_samesite_strict_lax_11087a3f4586007b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11087a3f4586007b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11087a3f4586007b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11087a3f4586007b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11087a3f4586007b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11087a3f4586007b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11087a3f4586007b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11087a3f4586007b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11087a3f4586007b)]
    #[bench::space_run(args = (8usize), setup = setup_native_11087a3f4586007b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11087a3f4586007b)]
    #[bench::alternating(args = (10usize), setup = setup_native_11087a3f4586007b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11087a3f4586007b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11087a3f4586007b)]
    fn native_11087a3f4586007b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11087a3f4586007b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11087a3f4586007b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11087A3F4586007B,
        GROUP_NAME,
        "count_rust_i_samesite_strict_lax_11087a3f4586007b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11087a3f4586007b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11087a3f4586007b)]
    fn rust_11087a3f4586007b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11087a3f4586007b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11087a3f4586007b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11087A3F4586007B,
        GROUP_NAME,
        "count_rust_i_samesite_strict_lax_11087a3f4586007b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11087a3f4586007b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11087a3f4586007b)]
    fn reference_11087a3f4586007b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11087a3f4586007b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06fd85e5195268b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06FD85E5195268B5,
        GROUP_NAME,
        "count_java_maven_docgen_roaster_api_06fd85e5195268b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06fd85e5195268b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06fd85e5195268b5)]
    fn native_06fd85e5195268b5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06fd85e5195268b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06fd85e5195268b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06FD85E5195268B5,
        GROUP_NAME,
        "count_rust_maven_docgen_roaster_api_06fd85e5195268b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06fd85e5195268b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06fd85e5195268b5)]
    fn rust_06fd85e5195268b5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06fd85e5195268b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06fd85e5195268b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06FD85E5195268B5,
        GROUP_NAME,
        "count_rust_maven_docgen_roaster_api_06fd85e5195268b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06fd85e5195268b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06fd85e5195268b5)]
    fn reference_06fd85e5195268b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06fd85e5195268b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e0ce902c5c6c44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E0CE902C5C6C44E,
        GROUP_NAME,
        "count_rust_parquet_csv_9e0ce902c5c6c44e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e0ce902c5c6c44e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e0ce902c5c6c44e)]
    fn rust_9e0ce902c5c6c44e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e0ce902c5c6c44e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e0ce902c5c6c44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E0CE902C5C6C44E,
        GROUP_NAME,
        "count_rust_parquet_csv_9e0ce902c5c6c44e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e0ce902c5c6c44e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e0ce902c5c6c44e)]
    fn reference_9e0ce902c5c6c44e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e0ce902c5c6c44e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e3b6b2eb629ed59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E3B6B2EB629ED59,
        GROUP_NAME,
        "count_java_s_any_none_s_2e3b6b2eb629ed59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e3b6b2eb629ed59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e3b6b2eb629ed59)]
    fn native_2e3b6b2eb629ed59(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e3b6b2eb629ed59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e3b6b2eb629ed59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E3B6B2EB629ED59,
        GROUP_NAME,
        "count_rust_s_any_none_s_2e3b6b2eb629ed59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e3b6b2eb629ed59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e3b6b2eb629ed59)]
    fn rust_2e3b6b2eb629ed59(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e3b6b2eb629ed59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e3b6b2eb629ed59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E3B6B2EB629ED59,
        GROUP_NAME,
        "count_rust_s_any_none_s_2e3b6b2eb629ed59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e3b6b2eb629ed59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e3b6b2eb629ed59)]
    fn reference_2e3b6b2eb629ed59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e3b6b2eb629ed59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d89ea996f9ee63d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D89EA996F9EE63D4,
        GROUP_NAME,
        "count_rust_bcdfijsz_l_d89ea996f9ee63d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d89ea996f9ee63d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d89ea996f9ee63d4)]
    fn rust_d89ea996f9ee63d4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d89ea996f9ee63d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d89ea996f9ee63d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D89EA996F9EE63D4,
        GROUP_NAME,
        "count_rust_bcdfijsz_l_d89ea996f9ee63d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d89ea996f9ee63d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d89ea996f9ee63d4)]
    fn reference_d89ea996f9ee63d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d89ea996f9ee63d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a2c879e7eadf0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A2C879E7EADF0B2,
        GROUP_NAME,
        "count_java_ref_refs_heads_refs_3a2c879e7eadf0b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a2c879e7eadf0b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a2c879e7eadf0b2)]
    fn native_3a2c879e7eadf0b2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a2c879e7eadf0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a2c879e7eadf0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A2C879E7EADF0B2,
        GROUP_NAME,
        "count_rust_ref_refs_heads_refs_3a2c879e7eadf0b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a2c879e7eadf0b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a2c879e7eadf0b2)]
    fn rust_3a2c879e7eadf0b2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a2c879e7eadf0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a2c879e7eadf0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A2C879E7EADF0B2,
        GROUP_NAME,
        "count_rust_ref_refs_heads_refs_3a2c879e7eadf0b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a2c879e7eadf0b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a2c879e7eadf0b2)]
    fn reference_3a2c879e7eadf0b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a2c879e7eadf0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32cfd2f2661292bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32CFD2F2661292BC,
        GROUP_NAME,
        "count_java_at_a_za_z0_32cfd2f2661292bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32cfd2f2661292bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32cfd2f2661292bc)]
    fn native_32cfd2f2661292bc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32cfd2f2661292bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32cfd2f2661292bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32CFD2F2661292BC,
        GROUP_NAME,
        "count_rust_at_a_za_z0_32cfd2f2661292bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32cfd2f2661292bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32cfd2f2661292bc)]
    fn rust_32cfd2f2661292bc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32cfd2f2661292bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32cfd2f2661292bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32CFD2F2661292BC,
        GROUP_NAME,
        "count_rust_at_a_za_z0_32cfd2f2661292bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32cfd2f2661292bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32cfd2f2661292bc)]
    fn reference_32cfd2f2661292bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32cfd2f2661292bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b57f8f3de3a657a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B57F8F3DE3A657A6,
        GROUP_NAME,
        "count_java_tag_a_za_z0_b57f8f3de3a657a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b57f8f3de3a657a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b57f8f3de3a657a6)]
    fn native_b57f8f3de3a657a6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b57f8f3de3a657a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b57f8f3de3a657a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B57F8F3DE3A657A6,
        GROUP_NAME,
        "count_rust_tag_a_za_z0_b57f8f3de3a657a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b57f8f3de3a657a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b57f8f3de3a657a6)]
    fn rust_b57f8f3de3a657a6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b57f8f3de3a657a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b57f8f3de3a657a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B57F8F3DE3A657A6,
        GROUP_NAME,
        "count_rust_tag_a_za_z0_b57f8f3de3a657a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b57f8f3de3a657a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b57f8f3de3a657a6)]
    fn reference_b57f8f3de3a657a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b57f8f3de3a657a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6be0b0417db8728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F6BE0B0417DB8728, GROUP_NAME, "count_java_w_w_f6be0b0417db8728")]
    #[bench::empty(args = (0usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6be0b0417db8728)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6be0b0417db8728)]
    fn native_f6be0b0417db8728(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6be0b0417db8728"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6be0b0417db8728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6BE0B0417DB8728, GROUP_NAME, "count_rust_w_w_f6be0b0417db8728")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6be0b0417db8728)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6be0b0417db8728)]
    fn rust_f6be0b0417db8728(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6be0b0417db8728"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6be0b0417db8728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6BE0B0417DB8728,
        GROUP_NAME,
        "count_rust_w_w_f6be0b0417db8728"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6be0b0417db8728)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6be0b0417db8728)]
    fn reference_f6be0b0417db8728(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6be0b0417db8728"
        );
        std::hint::black_box(result)
    }
    fn setup_native_023577d1213f9edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_023577D1213F9EDF,
        GROUP_NAME,
        "count_java_waiting_on_to_lock_023577d1213f9edf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_023577d1213f9edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_023577d1213f9edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_023577d1213f9edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_023577d1213f9edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_023577d1213f9edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_023577d1213f9edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_023577d1213f9edf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_023577d1213f9edf)]
    #[bench::space_run(args = (8usize), setup = setup_native_023577d1213f9edf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_023577d1213f9edf)]
    #[bench::alternating(args = (10usize), setup = setup_native_023577d1213f9edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_023577d1213f9edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_023577d1213f9edf)]
    fn native_023577d1213f9edf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_023577d1213f9edf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_023577d1213f9edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_023577D1213F9EDF,
        GROUP_NAME,
        "count_rust_waiting_on_to_lock_023577d1213f9edf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_023577d1213f9edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_023577d1213f9edf)]
    fn rust_023577d1213f9edf(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_023577d1213f9edf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_023577d1213f9edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_023577D1213F9EDF,
        GROUP_NAME,
        "count_rust_waiting_on_to_lock_023577d1213f9edf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_023577d1213f9edf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_023577d1213f9edf)]
    fn reference_023577d1213f9edf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_023577d1213f9edf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44fe8f37054223d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44FE8F37054223D4,
        GROUP_NAME,
        "count_java_return_s_s_iff_44fe8f37054223d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44fe8f37054223d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44fe8f37054223d4)]
    fn native_44fe8f37054223d4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44fe8f37054223d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44fe8f37054223d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44FE8F37054223D4,
        GROUP_NAME,
        "count_rust_return_s_s_iff_44fe8f37054223d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44fe8f37054223d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44fe8f37054223d4)]
    fn rust_44fe8f37054223d4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44fe8f37054223d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44fe8f37054223d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44FE8F37054223D4,
        GROUP_NAME,
        "count_rust_return_s_s_iff_44fe8f37054223d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44fe8f37054223d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44fe8f37054223d4)]
    fn reference_44fe8f37054223d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44fe8f37054223d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63884552616d36f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63884552616D36F0,
        GROUP_NAME,
        "count_java_return_s_the_s_63884552616d36f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63884552616d36f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63884552616d36f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63884552616d36f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63884552616d36f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63884552616d36f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63884552616d36f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63884552616d36f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63884552616d36f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_63884552616d36f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63884552616d36f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_63884552616d36f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63884552616d36f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63884552616d36f0)]
    fn native_63884552616d36f0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63884552616d36f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63884552616d36f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63884552616D36F0,
        GROUP_NAME,
        "count_rust_return_s_the_s_63884552616d36f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63884552616d36f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63884552616d36f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63884552616d36f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63884552616d36f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63884552616d36f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63884552616d36f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63884552616d36f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63884552616d36f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63884552616d36f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63884552616d36f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63884552616d36f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63884552616d36f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63884552616d36f0)]
    fn rust_63884552616d36f0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63884552616d36f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63884552616d36f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63884552616D36F0,
        GROUP_NAME,
        "count_rust_return_s_the_s_63884552616d36f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63884552616d36f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63884552616d36f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63884552616d36f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63884552616d36f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63884552616d36f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63884552616d36f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63884552616d36f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63884552616d36f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63884552616d36f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63884552616d36f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63884552616d36f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63884552616d36f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63884552616d36f0)]
    fn reference_63884552616d36f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63884552616d36f0"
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
                criterion::BenchmarkId::new(RUST_0CC9D66E8AE16F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cc9d66e8ae16f5e(regime);
                    bencher.iter(|| rust_0cc9d66e8ae16f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CC9D66E8AE16F5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cc9d66e8ae16f5e(regime);
                    bencher.iter(|| reference_0cc9d66e8ae16f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CD354DB1A774564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cd354db1a774564(regime);
                    bencher.iter(|| native_3cd354db1a774564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CD354DB1A774564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cd354db1a774564(regime);
                    bencher.iter(|| rust_3cd354db1a774564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CD354DB1A774564.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cd354db1a774564(regime);
                    bencher.iter(|| reference_3cd354db1a774564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CF52608FBBF7912.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cf52608fbbf7912(regime);
                    bencher.iter(|| rust_5cf52608fbbf7912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CF52608FBBF7912.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cf52608fbbf7912(regime);
                    bencher.iter(|| reference_5cf52608fbbf7912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC9D550C22EE9BC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc9d550c22ee9bc1(regime);
                    bencher.iter(|| native_cc9d550c22ee9bc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC9D550C22EE9BC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc9d550c22ee9bc1(regime);
                    bencher.iter(|| rust_cc9d550c22ee9bc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC9D550C22EE9BC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc9d550c22ee9bc1(regime);
                    bencher.iter(|| reference_cc9d550c22ee9bc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE67C4C8E2ED8729.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae67c4c8e2ed8729(regime);
                    bencher.iter(|| native_ae67c4c8e2ed8729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE67C4C8E2ED8729.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae67c4c8e2ed8729(regime);
                    bencher.iter(|| rust_ae67c4c8e2ed8729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE67C4C8E2ED8729.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae67c4c8e2ed8729(regime);
                    bencher.iter(|| reference_ae67c4c8e2ed8729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57B0EAA7086C3458.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57b0eaa7086c3458(regime);
                    bencher.iter(|| native_57b0eaa7086c3458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57B0EAA7086C3458.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57b0eaa7086c3458(regime);
                    bencher.iter(|| rust_57b0eaa7086c3458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57B0EAA7086C3458.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57b0eaa7086c3458(regime);
                    bencher.iter(|| reference_57b0eaa7086c3458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20A71BA5D37DDA4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20a71ba5d37dda4c(regime);
                    bencher.iter(|| native_20a71ba5d37dda4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20A71BA5D37DDA4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20a71ba5d37dda4c(regime);
                    bencher.iter(|| rust_20a71ba5d37dda4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20A71BA5D37DDA4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20a71ba5d37dda4c(regime);
                    bencher.iter(|| reference_20a71ba5d37dda4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0F3D2EC35849E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0f3d2ec35849e4b(regime);
                    bencher.iter(|| native_a0f3d2ec35849e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0F3D2EC35849E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0f3d2ec35849e4b(regime);
                    bencher.iter(|| rust_a0f3d2ec35849e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0F3D2EC35849E4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0f3d2ec35849e4b(regime);
                    bencher.iter(|| reference_a0f3d2ec35849e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_512F00C0D05FEC6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_512f00c0d05fec6b(regime);
                    bencher.iter(|| native_512f00c0d05fec6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_512F00C0D05FEC6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_512f00c0d05fec6b(regime);
                    bencher.iter(|| rust_512f00c0d05fec6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_512F00C0D05FEC6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_512f00c0d05fec6b(regime);
                    bencher.iter(|| reference_512f00c0d05fec6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_355B194FAC121736.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_355b194fac121736(regime);
                    bencher.iter(|| rust_355b194fac121736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_355B194FAC121736.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_355b194fac121736(regime);
                    bencher.iter(|| reference_355b194fac121736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54BE87A51652476B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54be87a51652476b(regime);
                    bencher.iter(|| native_54be87a51652476b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54BE87A51652476B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54be87a51652476b(regime);
                    bencher.iter(|| rust_54be87a51652476b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54BE87A51652476B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54be87a51652476b(regime);
                    bencher.iter(|| reference_54be87a51652476b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C75F1FA5B972E5C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c75f1fa5b972e5c4(regime);
                    bencher.iter(|| native_c75f1fa5b972e5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C75F1FA5B972E5C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c75f1fa5b972e5c4(regime);
                    bencher.iter(|| rust_c75f1fa5b972e5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C75F1FA5B972E5C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c75f1fa5b972e5c4(regime);
                    bencher.iter(|| reference_c75f1fa5b972e5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAE80D12DA96A966.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cae80d12da96a966(regime);
                    bencher.iter(|| native_cae80d12da96a966(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAE80D12DA96A966.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cae80d12da96a966(regime);
                    bencher.iter(|| rust_cae80d12da96a966(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAE80D12DA96A966.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cae80d12da96a966(regime);
                    bencher.iter(|| reference_cae80d12da96a966(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6984BB059C56A0B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6984bb059c56a0b5(regime);
                    bencher.iter(|| native_6984bb059c56a0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6984BB059C56A0B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6984bb059c56a0b5(regime);
                    bencher.iter(|| rust_6984bb059c56a0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6984BB059C56A0B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6984bb059c56a0b5(regime);
                    bencher.iter(|| reference_6984bb059c56a0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC4666DA9A65623E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc4666da9a65623e(regime);
                    bencher.iter(|| native_fc4666da9a65623e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC4666DA9A65623E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc4666da9a65623e(regime);
                    bencher.iter(|| rust_fc4666da9a65623e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC4666DA9A65623E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc4666da9a65623e(regime);
                    bencher.iter(|| reference_fc4666da9a65623e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCD367208E1D4C68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcd367208e1d4c68(regime);
                    bencher.iter(|| native_dcd367208e1d4c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD367208E1D4C68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd367208e1d4c68(regime);
                    bencher.iter(|| rust_dcd367208e1d4c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD367208E1D4C68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd367208e1d4c68(regime);
                    bencher.iter(|| reference_dcd367208e1d4c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EEE1AACBB0D6FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9eee1aacbb0d6fa7(regime);
                    bencher.iter(|| native_9eee1aacbb0d6fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EEE1AACBB0D6FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9eee1aacbb0d6fa7(regime);
                    bencher.iter(|| rust_9eee1aacbb0d6fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EEE1AACBB0D6FA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9eee1aacbb0d6fa7(regime);
                    bencher.iter(|| reference_9eee1aacbb0d6fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B19C59C807691A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b19c59c807691a7c(regime);
                    bencher.iter(|| native_b19c59c807691a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B19C59C807691A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b19c59c807691a7c(regime);
                    bencher.iter(|| rust_b19c59c807691a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B19C59C807691A7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b19c59c807691a7c(regime);
                    bencher.iter(|| reference_b19c59c807691a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57E164A53753AA89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57e164a53753aa89(regime);
                    bencher.iter(|| native_57e164a53753aa89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57E164A53753AA89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57e164a53753aa89(regime);
                    bencher.iter(|| rust_57e164a53753aa89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57E164A53753AA89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57e164a53753aa89(regime);
                    bencher.iter(|| reference_57e164a53753aa89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66D778386B11C772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66d778386b11c772(regime);
                    bencher.iter(|| native_66d778386b11c772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66D778386B11C772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66d778386b11c772(regime);
                    bencher.iter(|| rust_66d778386b11c772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66D778386B11C772.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66d778386b11c772(regime);
                    bencher.iter(|| reference_66d778386b11c772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11087A3F4586007B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11087a3f4586007b(regime);
                    bencher.iter(|| native_11087a3f4586007b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11087A3F4586007B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11087a3f4586007b(regime);
                    bencher.iter(|| rust_11087a3f4586007b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11087A3F4586007B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11087a3f4586007b(regime);
                    bencher.iter(|| reference_11087a3f4586007b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06FD85E5195268B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06fd85e5195268b5(regime);
                    bencher.iter(|| native_06fd85e5195268b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06FD85E5195268B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06fd85e5195268b5(regime);
                    bencher.iter(|| rust_06fd85e5195268b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06FD85E5195268B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06fd85e5195268b5(regime);
                    bencher.iter(|| reference_06fd85e5195268b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E0CE902C5C6C44E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e0ce902c5c6c44e(regime);
                    bencher.iter(|| rust_9e0ce902c5c6c44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E0CE902C5C6C44E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e0ce902c5c6c44e(regime);
                    bencher.iter(|| reference_9e0ce902c5c6c44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E3B6B2EB629ED59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e3b6b2eb629ed59(regime);
                    bencher.iter(|| native_2e3b6b2eb629ed59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E3B6B2EB629ED59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e3b6b2eb629ed59(regime);
                    bencher.iter(|| rust_2e3b6b2eb629ed59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E3B6B2EB629ED59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e3b6b2eb629ed59(regime);
                    bencher.iter(|| reference_2e3b6b2eb629ed59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D89EA996F9EE63D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d89ea996f9ee63d4(regime);
                    bencher.iter(|| rust_d89ea996f9ee63d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D89EA996F9EE63D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d89ea996f9ee63d4(regime);
                    bencher.iter(|| reference_d89ea996f9ee63d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A2C879E7EADF0B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a2c879e7eadf0b2(regime);
                    bencher.iter(|| native_3a2c879e7eadf0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A2C879E7EADF0B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a2c879e7eadf0b2(regime);
                    bencher.iter(|| rust_3a2c879e7eadf0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A2C879E7EADF0B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a2c879e7eadf0b2(regime);
                    bencher.iter(|| reference_3a2c879e7eadf0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32CFD2F2661292BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32cfd2f2661292bc(regime);
                    bencher.iter(|| native_32cfd2f2661292bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32CFD2F2661292BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32cfd2f2661292bc(regime);
                    bencher.iter(|| rust_32cfd2f2661292bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32CFD2F2661292BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32cfd2f2661292bc(regime);
                    bencher.iter(|| reference_32cfd2f2661292bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B57F8F3DE3A657A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b57f8f3de3a657a6(regime);
                    bencher.iter(|| native_b57f8f3de3a657a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B57F8F3DE3A657A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b57f8f3de3a657a6(regime);
                    bencher.iter(|| rust_b57f8f3de3a657a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B57F8F3DE3A657A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b57f8f3de3a657a6(regime);
                    bencher.iter(|| reference_b57f8f3de3a657a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6BE0B0417DB8728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6be0b0417db8728(regime);
                    bencher.iter(|| native_f6be0b0417db8728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6BE0B0417DB8728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6be0b0417db8728(regime);
                    bencher.iter(|| rust_f6be0b0417db8728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6BE0B0417DB8728.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6be0b0417db8728(regime);
                    bencher.iter(|| reference_f6be0b0417db8728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_023577D1213F9EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_023577d1213f9edf(regime);
                    bencher.iter(|| native_023577d1213f9edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_023577D1213F9EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_023577d1213f9edf(regime);
                    bencher.iter(|| rust_023577d1213f9edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_023577D1213F9EDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_023577d1213f9edf(regime);
                    bencher.iter(|| reference_023577d1213f9edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44FE8F37054223D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44fe8f37054223d4(regime);
                    bencher.iter(|| native_44fe8f37054223d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44FE8F37054223D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44fe8f37054223d4(regime);
                    bencher.iter(|| rust_44fe8f37054223d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44FE8F37054223D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44fe8f37054223d4(regime);
                    bencher.iter(|| reference_44fe8f37054223d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63884552616D36F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63884552616d36f0(regime);
                    bencher.iter(|| native_63884552616d36f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63884552616D36F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63884552616d36f0(regime);
                    bencher.iter(|| rust_63884552616d36f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63884552616D36F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63884552616d36f0(regime);
                    bencher.iter(|| reference_63884552616d36f0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0CC9D66E8AE16F5E , REFERENCE_0CC9D66E8AE16F5E , NATIVE_3CD354DB1A774564 , RUST_3CD354DB1A774564 , REFERENCE_3CD354DB1A774564 , RUST_5CF52608FBBF7912 , REFERENCE_5CF52608FBBF7912 , NATIVE_CC9D550C22EE9BC1 , RUST_CC9D550C22EE9BC1 , REFERENCE_CC9D550C22EE9BC1 , NATIVE_AE67C4C8E2ED8729 , RUST_AE67C4C8E2ED8729 , REFERENCE_AE67C4C8E2ED8729 , NATIVE_57B0EAA7086C3458 , RUST_57B0EAA7086C3458 , REFERENCE_57B0EAA7086C3458 , NATIVE_20A71BA5D37DDA4C , RUST_20A71BA5D37DDA4C , REFERENCE_20A71BA5D37DDA4C , NATIVE_A0F3D2EC35849E4B , RUST_A0F3D2EC35849E4B , REFERENCE_A0F3D2EC35849E4B , NATIVE_512F00C0D05FEC6B , RUST_512F00C0D05FEC6B , REFERENCE_512F00C0D05FEC6B , RUST_355B194FAC121736 , REFERENCE_355B194FAC121736 , NATIVE_54BE87A51652476B , RUST_54BE87A51652476B , REFERENCE_54BE87A51652476B , NATIVE_C75F1FA5B972E5C4 , RUST_C75F1FA5B972E5C4 , REFERENCE_C75F1FA5B972E5C4 , NATIVE_CAE80D12DA96A966 , RUST_CAE80D12DA96A966 , REFERENCE_CAE80D12DA96A966 , NATIVE_6984BB059C56A0B5 , RUST_6984BB059C56A0B5 , REFERENCE_6984BB059C56A0B5 , NATIVE_FC4666DA9A65623E , RUST_FC4666DA9A65623E , REFERENCE_FC4666DA9A65623E , NATIVE_DCD367208E1D4C68 , RUST_DCD367208E1D4C68 , REFERENCE_DCD367208E1D4C68 , NATIVE_9EEE1AACBB0D6FA7 , RUST_9EEE1AACBB0D6FA7 , REFERENCE_9EEE1AACBB0D6FA7 , NATIVE_B19C59C807691A7C , RUST_B19C59C807691A7C , REFERENCE_B19C59C807691A7C , NATIVE_57E164A53753AA89 , RUST_57E164A53753AA89 , REFERENCE_57E164A53753AA89 , NATIVE_66D778386B11C772 , RUST_66D778386B11C772 , REFERENCE_66D778386B11C772 , NATIVE_11087A3F4586007B , RUST_11087A3F4586007B , REFERENCE_11087A3F4586007B , NATIVE_06FD85E5195268B5 , RUST_06FD85E5195268B5 , REFERENCE_06FD85E5195268B5 , RUST_9E0CE902C5C6C44E , REFERENCE_9E0CE902C5C6C44E , NATIVE_2E3B6B2EB629ED59 , RUST_2E3B6B2EB629ED59 , REFERENCE_2E3B6B2EB629ED59 , RUST_D89EA996F9EE63D4 , REFERENCE_D89EA996F9EE63D4 , NATIVE_3A2C879E7EADF0B2 , RUST_3A2C879E7EADF0B2 , REFERENCE_3A2C879E7EADF0B2 , NATIVE_32CFD2F2661292BC , RUST_32CFD2F2661292BC , REFERENCE_32CFD2F2661292BC , NATIVE_B57F8F3DE3A657A6 , RUST_B57F8F3DE3A657A6 , REFERENCE_B57F8F3DE3A657A6 , NATIVE_F6BE0B0417DB8728 , RUST_F6BE0B0417DB8728 , REFERENCE_F6BE0B0417DB8728 , NATIVE_023577D1213F9EDF , RUST_023577D1213F9EDF , REFERENCE_023577D1213F9EDF , NATIVE_44FE8F37054223D4 , RUST_44FE8F37054223D4 , REFERENCE_44FE8F37054223D4 , NATIVE_63884552616D36F0 , RUST_63884552616D36F0 , REFERENCE_63884552616D36F0] , } , } ,);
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
