//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_lookahead_000";
regexity::regex!(Native0, "%\\{([^}]*?)}(.+?(?=%\\{)|.*$)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(([^.?!]|[.?!](?!\\s|$))*+[.?!])(\\s|$)",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?!file\\b)\\w+?://.*", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:^|\\||\\()\\s*(?:FROM|TS)\\s+([^|()]+?)(?=\\s+METADATA\\b|\\s*[|()]|\\s*$)",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "([^\\p{Punct}\\s-]{20})(?=[^\\p{Punct}\\s-]{10})",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "..(?!$)", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "<(?=[^/!\\p{Alpha}])", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\[\"?source\"?(?:\\.[^,]+)?,\\s*\"?([-\\w]+)\"?(,((?!id=).)*(id=\"?([-\\w]+)\"?)?(.*))?].*",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\[((?:java|javax)\\.[\\w.]+)](?!\\()",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\[([^]]+)](?!\\[)", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\s+([^|()]+?)(?=\\s*[|()]|\\s*$)",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^( *)//\\s*tag::(?!noformat)(.+?)\\s*$",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(?![a-z]$)(?![a-z][A-Z])[a-z][a-z0-9]*+(?:[A-Z][a-z0-9]*+)*+$",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(?:TLS|SSL)_((?:(?!_WITH_).)+)_WITH_(.*)_(.*)$",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^[ \t]*([0-9]+)[ \t]*([0-9 ]+)(?!([a-zA-Z]+[0-9]+))([a-zA-Z]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^org\\.apache\\.maven:maven-api-(?!impl).*",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^org\\.apache\\.kafka\\.(?:connect\\.(?:transforms\\.(?!Transformation|predicates\\.Predicate$).*|json\\..*|file\\..*|mirror\\..*|mirror-client\\..*|converters\\..*|storage\\.StringConverter|storage\\.SimpleHeaderConverter|rest\\.basic\\.auth\\.extension\\.BasicAuthSecurityRestExtension|connector\\.policy\\.(?!ConnectorClientConfig(?:OverridePolicy|Request(?:\\$ClientType)?)$).*)|common\\.config\\.provider\\.(?!ConfigProvider$).*)$",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "hadoop-common-2(?!.*tests)", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "hadoop-common-3(?!.*tests)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 412usize,
        id: "976c5c448d9fb349",
        pattern: "%\\{([^}]*?)}(.+?(?=%\\{)|.*$)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectParser.java",
        dialect: "java",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    %\\{([^}]*?)}(.+?(?=%\\{)|.*$)\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 588usize,
        id: "d12ade6ebe5fd468",
        pattern: "(([^.?!]|[.?!](?!\\s|$))*+[.?!])(\\s|$)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/JavadocPropertiesGenerator.java",
        dialect: "java",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (([^.?!]|[.?!](?!\\s|$))*+[.?!])(\\s|$)\n                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 832usize,
        id: "e21bd39c7ffecb07",
        pattern: "(?!file\\b)\\w+?://.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime/src/main/java/org/apache/flink/runtime/state/filesystem/FileStateHandle.java",
        dialect: "java",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?!file\\b)\\w+?://.*\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1078usize,
        id: "f59b17d15a57f24a",
        pattern: "(?:^|\\||\\()\\s*(?:FROM|TS)\\s+([^|()]+?)(?=\\s+METADATA\\b|\\s*[|()]|\\s*$)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql/src/internalClusterTest/java/org/elasticsearch/xpack/esql/EsqlQueryDatasetResolver.java",
        dialect: "java",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:^|\\||\\()\\s*(?:FROM|TS)\\s+([^|()]+?)(?=\\s+METADATA\\b|\\s*[|()]|\\s*$)\n                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 2521usize,
        id: "0b6cadc596a5ec88",
        pattern: "([^\\p{Punct}\\s-]{20})(?=[^\\p{Punct}\\s-]{10})",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/Functions.java",
        dialect: "java",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^\\p{Punct}\\s-]{20})(?=[^\\p{Punct}\\s-]{10})\n                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 3553usize,
        id: "aee6c7c382b1a494",
        pattern: "..(?!$)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/authentication/authenticators/x509/CertificateValidator.java",
        dialect: "java",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ..(?!$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 4247usize,
        id: "6970f9e6596d48dc",
        pattern: "<(?=[^/!\\p{Alpha}])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/core-impl/src/com/intellij/codeInsight/documentation/PlatformDocumentationUtil.java",
        dialect: "java",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    <(?=[^/!\\p{Alpha}])\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7314usize,
        id: "e3ed49cd1ce9f5cc",
        pattern: "\\[\"?source\"?(?:\\.[^,]+)?,\\s*\"?([-\\w]+)\"?(,((?!id=).)*(id=\"?([-\\w]+)\"?)?(.*))?].*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/doc/AsciidocSnippetParser.java",
        dialect: "java",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\[\"?source\"?(?:\\.[^,]+)?,\\s*\"?([-\\w]+)\"?(,((?!id=).)*(id=\"?([-\\w]+)\"?)?(.*))?].*\n                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7318usize,
        id: "4be53607590b15e1",
        pattern: "\\[((?:java|javax)\\.[\\w.]+)](?!\\()",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-generator/src/main/kotlin/dev/detekt/generator/printer/RulePrinter.kt",
        dialect: "java",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\[((?:java|javax)\\.[\\w.]+)](?!\\()\n                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7361usize,
        id: "03922e88d0a08f96",
        pattern: "\\[([^]]+)](?!\\[)",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedImport.kt",
        dialect: "java",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\[([^]]+)](?!\\[)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7785usize,
        id: "8cc0b7e9c00a5ba8",
        pattern: "\\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\s+([^|()]+?)(?=\\s*[|()]|\\s*$)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql/src/internalClusterTest/java/org/elasticsearch/xpack/esql/EsqlQueryDatasetResolver.java",
        dialect: "java",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\s+([^|()]+?)(?=\\s*[|()]|\\s*$)\n                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 8730usize,
        id: "98865c30a037c49e",
        pattern: "^( *)//\\s*tag::(?!noformat)(.+?)\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-conventions/src/main/java/org/elasticsearch/gradle/internal/checkstyle/SnippetLengthCheck.java",
        dialect: "java",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^( *)//\\s*tag::(?!noformat)(.+?)\\s*$\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 9000usize,
        id: "14655722386a6b6e",
        pattern: "^(?![a-z]$)(?![a-z][A-Z])[a-z][a-z0-9]*+(?:[A-Z][a-z0-9]*+)*+$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleNonConstantFieldNameCheck.java",
        dialect: "java",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?![a-z]$)(?![a-z][A-Z])[a-z][a-z0-9]*+(?:[A-Z][a-z0-9]*+)*+$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9126usize,
        id: "b2b5c01042311947",
        pattern: "^(?:TLS|SSL)_((?:(?!_WITH_).)+)_WITH_(.*)_(.*)$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/CipherSuiteConverter.java",
        dialect: "java",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?:TLS|SSL)_((?:(?!_WITH_).)+)_WITH_(.*)_(.*)$\n                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 10906usize,
        id: "292ce2c3f0e51ac0",
        pattern: "^[ \t]*([0-9]+)[ \t]*([0-9 ]+)(?!([a-zA-Z]+[0-9]+))([a-zA-Z]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
        dialect: "java",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[ \t]*([0-9]+)[ \t]*([0-9 ]+)(?!([a-zA-Z]+[0-9]+))([a-zA-Z]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)\n                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 12764usize,
        id: "ecad23248a66c984",
        pattern: "^org\\.apache\\.maven:maven-api-(?!impl).*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
        dialect: "java",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^org\\.apache\\.maven:maven-api-(?!impl).*\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 12761usize,
        id: "05d45158f996ef2f",
        pattern: "^org\\.apache\\.kafka\\.(?:connect\\.(?:transforms\\.(?!Transformation|predicates\\.Predicate$).*|json\\..*|file\\..*|mirror\\..*|mirror-client\\..*|converters\\..*|storage\\.StringConverter|storage\\.SimpleHeaderConverter|rest\\.basic\\.auth\\.extension\\.BasicAuthSecurityRestExtension|connector\\.policy\\.(?!ConnectorClientConfig(?:OverridePolicy|Request(?:\\$ClientType)?)$).*)|common\\.config\\.provider\\.(?!ConfigProvider$).*)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/connect/runtime/src/main/java/org/apache/kafka/connect/runtime/isolation/PluginUtils.java",
        dialect: "java",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^org\\.apache\\.kafka\\.(?:connect\\.(?:transforms\\.(?!Transformation|predicates\\.Predicate$).*|json\\..*|file\\..*|mirror\\..*|mirror-client\\..*|converters\\..*|storage\\.StringConverter|storage\\.SimpleHeaderConverter|rest\\.basic\\.auth\\.extension\\.BasicAuthSecurityRestExtension|connector\\.policy\\.(?!ConnectorClientConfig(?:OverridePolicy|Request(?:\\$ClientType)?)$).*)|common\\.config\\.provider\\.(?!ConfigProvider$).*)$\n                                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13345usize,
        id: "814c8b758fabc1f7",
        pattern: "hadoop-common-2(?!.*tests)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/dependencies/patches/hdfs/HdfsClassPatcher.java",
        dialect: "java",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    hadoop-common-2(?!.*tests)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13346usize,
        id: "bd6d03d7f24c16de",
        pattern: "hadoop-common-3(?!.*tests)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/dependencies/patches/hdfs/HdfsClassPatcher.java",
        dialect: "java",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    hadoop-common-3(?!.*tests)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_976c5c448d9fb349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_976C5C448D9FB349,
        GROUP_NAME,
        "count_java_pattern_976c5c448d9fb349"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::zero_run(args = (7usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::space_run(args = (8usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::newline_run(args = (9usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::alternating(args = (10usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_976c5c448d9fb349)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_976c5c448d9fb349)]
    fn native_976c5c448d9fb349(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_976c5c448d9fb349"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d12ade6ebe5fd468(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D12ADE6EBE5FD468, GROUP_NAME, "count_java_s_s_d12ade6ebe5fd468")]
    #[bench::empty(args = (0usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::space_run(args = (8usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::alternating(args = (10usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d12ade6ebe5fd468)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d12ade6ebe5fd468)]
    fn native_d12ade6ebe5fd468(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d12ade6ebe5fd468"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e21bd39c7ffecb07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E21BD39C7FFECB07,
        GROUP_NAME,
        "count_java_file_b_w_e21bd39c7ffecb07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::space_run(args = (8usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::alternating(args = (10usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e21bd39c7ffecb07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e21bd39c7ffecb07)]
    fn native_e21bd39c7ffecb07(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e21bd39c7ffecb07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f59b17d15a57f24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F59B17D15A57F24A,
        GROUP_NAME,
        "count_java_s_from_ts_s_f59b17d15a57f24a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f59b17d15a57f24a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f59b17d15a57f24a)]
    fn native_f59b17d15a57f24a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f59b17d15a57f24a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b6cadc596a5ec88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B6CADC596A5EC88,
        GROUP_NAME,
        "count_java_p_punct_s_20_0b6cadc596a5ec88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b6cadc596a5ec88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b6cadc596a5ec88)]
    fn native_0b6cadc596a5ec88(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b6cadc596a5ec88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aee6c7c382b1a494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEE6C7C382B1A494,
        GROUP_NAME,
        "count_java_pattern_aee6c7c382b1a494"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::space_run(args = (8usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::alternating(args = (10usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aee6c7c382b1a494)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aee6c7c382b1a494)]
    fn native_aee6c7c382b1a494(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aee6c7c382b1a494"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6970f9e6596d48dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6970F9E6596D48DC,
        GROUP_NAME,
        "count_java_p_alpha_6970f9e6596d48dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6970f9e6596d48dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6970f9e6596d48dc)]
    fn native_6970f9e6596d48dc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6970f9e6596d48dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3ed49cd1ce9f5cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3ED49CD1CE9F5CC,
        GROUP_NAME,
        "count_java_source_s_w_id_e3ed49cd1ce9f5cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3ed49cd1ce9f5cc)]
    fn native_e3ed49cd1ce9f5cc(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3ed49cd1ce9f5cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4be53607590b15e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BE53607590B15E1,
        GROUP_NAME,
        "count_java_java_javax_w_4be53607590b15e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4be53607590b15e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4be53607590b15e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4be53607590b15e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4be53607590b15e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4be53607590b15e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4be53607590b15e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4be53607590b15e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4be53607590b15e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4be53607590b15e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4be53607590b15e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4be53607590b15e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4be53607590b15e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4be53607590b15e1)]
    fn native_4be53607590b15e1(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4be53607590b15e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03922e88d0a08f96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03922E88D0A08F96,
        GROUP_NAME,
        "count_java_pattern_03922e88d0a08f96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::space_run(args = (8usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::alternating(args = (10usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03922e88d0a08f96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03922e88d0a08f96)]
    fn native_03922e88d0a08f96(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03922e88d0a08f96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cc0b7e9c00a5ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CC0B7E9C00A5BA8,
        GROUP_NAME,
        "count_java_blookup_s_join_s_8cc0b7e9c00a5ba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cc0b7e9c00a5ba8)]
    fn native_8cc0b7e9c00a5ba8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cc0b7e9c00a5ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98865c30a037c49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98865C30A037C49E,
        GROUP_NAME,
        "count_java_s_tag_noformat_s_98865c30a037c49e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98865c30a037c49e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98865c30a037c49e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98865c30a037c49e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98865c30a037c49e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98865c30a037c49e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98865c30a037c49e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98865c30a037c49e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98865c30a037c49e)]
    #[bench::space_run(args = (8usize), setup = setup_native_98865c30a037c49e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98865c30a037c49e)]
    #[bench::alternating(args = (10usize), setup = setup_native_98865c30a037c49e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98865c30a037c49e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98865c30a037c49e)]
    fn native_98865c30a037c49e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98865c30a037c49e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14655722386a6b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14655722386A6B6E,
        GROUP_NAME,
        "count_java_a_z_a_z_14655722386a6b6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14655722386a6b6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14655722386a6b6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14655722386a6b6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14655722386a6b6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14655722386a6b6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14655722386a6b6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14655722386a6b6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14655722386a6b6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_14655722386a6b6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14655722386a6b6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_14655722386a6b6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14655722386a6b6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14655722386a6b6e)]
    fn native_14655722386a6b6e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14655722386a6b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2b5c01042311947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2B5C01042311947,
        GROUP_NAME,
        "count_java_tls_ssl_with_with_b2b5c01042311947"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2b5c01042311947)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2b5c01042311947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2b5c01042311947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2b5c01042311947)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2b5c01042311947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2b5c01042311947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2b5c01042311947)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2b5c01042311947)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2b5c01042311947)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2b5c01042311947)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2b5c01042311947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2b5c01042311947)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2b5c01042311947)]
    fn native_b2b5c01042311947(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2b5c01042311947"
        );
        std::hint::black_box(result)
    }
    fn setup_native_292ce2c3f0e51ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_292CE2C3F0E51AC0,
        GROUP_NAME,
        "count_java_0_9_0_9_292ce2c3f0e51ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_292ce2c3f0e51ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_292ce2c3f0e51ac0)]
    fn native_292ce2c3f0e51ac0(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_292ce2c3f0e51ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecad23248a66c984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECAD23248A66C984,
        GROUP_NAME,
        "count_java_org_apache_maven_maven_ecad23248a66c984"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecad23248a66c984)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecad23248a66c984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecad23248a66c984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecad23248a66c984)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecad23248a66c984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecad23248a66c984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecad23248a66c984)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecad23248a66c984)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecad23248a66c984)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecad23248a66c984)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecad23248a66c984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecad23248a66c984)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecad23248a66c984)]
    fn native_ecad23248a66c984(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecad23248a66c984"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05d45158f996ef2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05D45158F996EF2F,
        GROUP_NAME,
        "count_java_org_apache_kafka_connect_05d45158f996ef2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05d45158f996ef2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05d45158f996ef2f)]
    fn native_05d45158f996ef2f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05d45158f996ef2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_814c8b758fabc1f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_814C8B758FABC1F7,
        GROUP_NAME,
        "count_java_hadoop_common_2_tests_814c8b758fabc1f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_814c8b758fabc1f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_814c8b758fabc1f7)]
    fn native_814c8b758fabc1f7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_814c8b758fabc1f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd6d03d7f24c16de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD6D03D7F24C16DE,
        GROUP_NAME,
        "count_java_hadoop_common_3_tests_bd6d03d7f24c16de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd6d03d7f24c16de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd6d03d7f24c16de)]
    fn native_bd6d03d7f24c16de(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd6d03d7f24c16de"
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
                criterion::BenchmarkId::new(NATIVE_976C5C448D9FB349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_976c5c448d9fb349(regime);
                    bencher.iter(|| native_976c5c448d9fb349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D12ADE6EBE5FD468.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d12ade6ebe5fd468(regime);
                    bencher.iter(|| native_d12ade6ebe5fd468(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E21BD39C7FFECB07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e21bd39c7ffecb07(regime);
                    bencher.iter(|| native_e21bd39c7ffecb07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F59B17D15A57F24A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f59b17d15a57f24a(regime);
                    bencher.iter(|| native_f59b17d15a57f24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B6CADC596A5EC88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b6cadc596a5ec88(regime);
                    bencher.iter(|| native_0b6cadc596a5ec88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEE6C7C382B1A494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aee6c7c382b1a494(regime);
                    bencher.iter(|| native_aee6c7c382b1a494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6970F9E6596D48DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6970f9e6596d48dc(regime);
                    bencher.iter(|| native_6970f9e6596d48dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3ED49CD1CE9F5CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3ed49cd1ce9f5cc(regime);
                    bencher.iter(|| native_e3ed49cd1ce9f5cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BE53607590B15E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4be53607590b15e1(regime);
                    bencher.iter(|| native_4be53607590b15e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03922E88D0A08F96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03922e88d0a08f96(regime);
                    bencher.iter(|| native_03922e88d0a08f96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CC0B7E9C00A5BA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cc0b7e9c00a5ba8(regime);
                    bencher.iter(|| native_8cc0b7e9c00a5ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98865C30A037C49E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98865c30a037c49e(regime);
                    bencher.iter(|| native_98865c30a037c49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14655722386A6B6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14655722386a6b6e(regime);
                    bencher.iter(|| native_14655722386a6b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2B5C01042311947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2b5c01042311947(regime);
                    bencher.iter(|| native_b2b5c01042311947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_292CE2C3F0E51AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_292ce2c3f0e51ac0(regime);
                    bencher.iter(|| native_292ce2c3f0e51ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECAD23248A66C984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecad23248a66c984(regime);
                    bencher.iter(|| native_ecad23248a66c984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05D45158F996EF2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05d45158f996ef2f(regime);
                    bencher.iter(|| native_05d45158f996ef2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_814C8B758FABC1F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_814c8b758fabc1f7(regime);
                    bencher.iter(|| native_814c8b758fabc1f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD6D03D7F24C16DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd6d03d7f24c16de(regime);
                    bencher.iter(|| native_bd6d03d7f24c16de(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_976C5C448D9FB349 , NATIVE_D12ADE6EBE5FD468 , NATIVE_E21BD39C7FFECB07 , NATIVE_F59B17D15A57F24A , NATIVE_0B6CADC596A5EC88 , NATIVE_AEE6C7C382B1A494 , NATIVE_6970F9E6596D48DC , NATIVE_E3ED49CD1CE9F5CC , NATIVE_4BE53607590B15E1 , NATIVE_03922E88D0A08F96 , NATIVE_8CC0B7E9C00A5BA8 , NATIVE_98865C30A037C49E , NATIVE_14655722386A6B6E , NATIVE_B2B5C01042311947 , NATIVE_292CE2C3F0E51AC0 , NATIVE_ECAD23248A66C984 , NATIVE_05D45158F996EF2F , NATIVE_814C8B758FABC1F7 , NATIVE_BD6D03D7F24C16DE] , } , } ,);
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
