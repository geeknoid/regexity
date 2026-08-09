//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_008";
regexity::regex!(Native0, "lenient *= *(.+)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "lenient *= *(.+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Certificate information:\\s?", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Certificate information:\\s?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Username:\\s?", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Username:\\s?", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "Are you sure you want to continue connecting \\(yes/no\\)\\?\\s?",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "Are you sure you want to continue connecting \\(yes/no\\)\\?\\s?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "</?a[^>]*>", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "</?a[^>]*>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "remote\\schanged(.+)which\\slocal\\sdeleted\\s.+",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "remote\\schanged(.+)which\\slocal\\sdeleted\\s.+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "<#import \"/templates/guide.adoc\" as (?<importName>[^ ]*)>",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "<#import \"/templates/guide.adoc\" as (?<importName>[^ ]*)>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\(\\[.\\)Ljava/nio/[A-Za-z]+Buffer;",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\(\\[.\\)Ljava/nio/[A-Za-z]+Buffer;",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^,\\] ]{2,}", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^,\\] ]{2,}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\\w;, \\-]+", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\\w;, \\-]+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\p{L}\\p{N}_$]+", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\p{L}\\p{N}_$]+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\p{IsWhite_Space}+", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\p{IsWhite_Space}+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[a-z\\d\\+\\-\\.\\_]+", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[a-z\\d\\+\\-\\.\\_]+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[a-zA-Z0-9\\s,\\-_]+", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[a-zA-Z0-9\\s,\\-_]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?s).*", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?s).*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\p{L}*", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\p{L}*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[a-zA-Z\\d_.-]*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[a-zA-Z\\d_.-]*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[\\p{L}\\p{N}\\s\\-_',:\\[\\]!\\./\\\\\\(\\)&]*",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[\\p{L}\\p{N}\\s\\-_',:\\[\\]!\\./\\\\\\(\\)&]*",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 13509usize,
        id: "08bec38468a1fcc5",
        pattern: "lenient *= *(.+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/sql/sql-cli/src/main/java/org/elasticsearch/xpack/sql/cli/command/LenientCliCommand.java",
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
        index: 4766usize,
        id: "2a2f4dd0367e3012",
        pattern: "Certificate information:\\s?",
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
        index: 5222usize,
        id: "8c6d5bba8c30bb41",
        pattern: "Username:\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalUserNamePasswordModule.java",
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
        index: 4637usize,
        id: "ef1f3a1f675c7357",
        pattern: "Are you sure you want to continue connecting \\(yes/no\\)\\?\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalSshModule.java",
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
        index: 4278usize,
        id: "134c3fbb2c31d67c",
        pattern: "</?a[^>]*>",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 13700usize,
        id: "e0c06b9532b67285",
        pattern: "remote\\schanged(.+)which\\slocal\\sdeleted\\s.+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/hg4idea/src/org/zmlx/hg4idea/execution/HgDeleteModifyPromptHandler.java",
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
        index: 4225usize,
        id: "bd7510931511ca0b",
        pattern: "<#import \"/templates/guide.adoc\" as (?<importName>[^ ]*)>",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/docs/maven-plugin/src/main/java/org/keycloak/guides/maven/GuideParser.java",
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
        index: 6529usize,
        id: "161e70947a99b117",
        pattern: "\\(\\[.\\)Ljava/nio/[A-Za-z]+Buffer;",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindReturnRef.java",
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
        index: 5863usize,
        id: "064118a6b4453e2a",
        pattern: "[^,\\] ]{2,}",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.logging/share/classes/sun/net/www/protocol/http/logging/HttpLogFormatter.java",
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
        index: 5795usize,
        id: "0cba03df50bae0fb",
        pattern: "[\\w;, \\-]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 5703usize,
        id: "45267eaab5cf6fc3",
        pattern: "[\\p{L}\\p{N}_$]+",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-expression/src/main/java/org/springframework/expression/spel/standard/InternalSpelExpressionParser.java",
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
        index: 8114usize,
        id: "4fe1618c0ec9464e",
        pattern: "\\p{IsWhite_Space}+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/ml/inference/preprocessing/customwordembedding/FeatureUtils.java",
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
        index: 6194usize,
        id: "87c95e781278b8cb",
        pattern: "[a-z\\d\\+\\-\\.\\_]+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jpackage/linux/classes/jdk/jpackage/internal/LinuxPackageBuilder.java",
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
        index: 6159usize,
        id: "cb060e1e13348c39",
        pattern: "[a-zA-Z0-9\\s,\\-_]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 1715usize,
        id: "0b868578fe06a368",
        pattern: "(?s).*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/util/Scanner.java",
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
        index: 8118usize,
        id: "3f8529b0cfaa1a01",
        pattern: "\\p{L}*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/PropertiesSplitter.java",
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
        index: 6170usize,
        id: "5b1f688aed90ffd5",
        pattern: "[a-zA-Z\\d_.-]*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 5700usize,
        id: "ff4798e8f09ca882",
        pattern: "[\\p{L}\\p{N}\\s\\-_',:\\[\\]!\\./\\\\\\(\\)&]*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
];
mod measurements {
    use super::*;
    fn setup_native_08bec38468a1fcc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08BEC38468A1FCC5,
        GROUP_NAME,
        "count_java_lenient_08bec38468a1fcc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08bec38468a1fcc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08bec38468a1fcc5)]
    fn native_08bec38468a1fcc5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08bec38468a1fcc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08bec38468a1fcc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08BEC38468A1FCC5,
        GROUP_NAME,
        "count_rust_lenient_08bec38468a1fcc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08bec38468a1fcc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08bec38468a1fcc5)]
    fn rust_08bec38468a1fcc5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08bec38468a1fcc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08bec38468a1fcc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08BEC38468A1FCC5,
        GROUP_NAME,
        "count_rust_lenient_08bec38468a1fcc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08bec38468a1fcc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08bec38468a1fcc5)]
    fn reference_08bec38468a1fcc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08bec38468a1fcc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a2f4dd0367e3012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A2F4DD0367E3012,
        GROUP_NAME,
        "count_java_certificate_information_s_2a2f4dd0367e3012"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a2f4dd0367e3012)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a2f4dd0367e3012)]
    fn native_2a2f4dd0367e3012(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a2f4dd0367e3012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a2f4dd0367e3012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A2F4DD0367E3012,
        GROUP_NAME,
        "count_rust_certificate_information_s_2a2f4dd0367e3012"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a2f4dd0367e3012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a2f4dd0367e3012)]
    fn rust_2a2f4dd0367e3012(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a2f4dd0367e3012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a2f4dd0367e3012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A2F4DD0367E3012,
        GROUP_NAME,
        "count_rust_certificate_information_s_2a2f4dd0367e3012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a2f4dd0367e3012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a2f4dd0367e3012)]
    fn reference_2a2f4dd0367e3012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a2f4dd0367e3012"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c6d5bba8c30bb41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C6D5BBA8C30BB41,
        GROUP_NAME,
        "count_java_username_s_8c6d5bba8c30bb41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c6d5bba8c30bb41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c6d5bba8c30bb41)]
    fn native_8c6d5bba8c30bb41(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c6d5bba8c30bb41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c6d5bba8c30bb41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C6D5BBA8C30BB41,
        GROUP_NAME,
        "count_rust_username_s_8c6d5bba8c30bb41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c6d5bba8c30bb41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c6d5bba8c30bb41)]
    fn rust_8c6d5bba8c30bb41(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c6d5bba8c30bb41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c6d5bba8c30bb41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C6D5BBA8C30BB41,
        GROUP_NAME,
        "count_rust_username_s_8c6d5bba8c30bb41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c6d5bba8c30bb41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c6d5bba8c30bb41)]
    fn reference_8c6d5bba8c30bb41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c6d5bba8c30bb41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef1f3a1f675c7357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF1F3A1F675C7357,
        GROUP_NAME,
        "count_java_are_you_sure_you_ef1f3a1f675c7357"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef1f3a1f675c7357)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef1f3a1f675c7357)]
    fn native_ef1f3a1f675c7357(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef1f3a1f675c7357"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef1f3a1f675c7357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF1F3A1F675C7357,
        GROUP_NAME,
        "count_rust_are_you_sure_you_ef1f3a1f675c7357"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef1f3a1f675c7357)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef1f3a1f675c7357)]
    fn rust_ef1f3a1f675c7357(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef1f3a1f675c7357"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef1f3a1f675c7357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF1F3A1F675C7357,
        GROUP_NAME,
        "count_rust_are_you_sure_you_ef1f3a1f675c7357"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef1f3a1f675c7357)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef1f3a1f675c7357)]
    fn reference_ef1f3a1f675c7357(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef1f3a1f675c7357"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_134c3fbb2c31d67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_134C3FBB2C31D67C, GROUP_NAME, "count_rust_a_134c3fbb2c31d67c")]
    #[bench::empty(args = (0usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_134c3fbb2c31d67c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_134c3fbb2c31d67c)]
    fn rust_134c3fbb2c31d67c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_134c3fbb2c31d67c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_134c3fbb2c31d67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_134C3FBB2C31D67C,
        GROUP_NAME,
        "count_rust_a_134c3fbb2c31d67c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_134c3fbb2c31d67c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_134c3fbb2c31d67c)]
    fn reference_134c3fbb2c31d67c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_134c3fbb2c31d67c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0c06b9532b67285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0C06B9532B67285,
        GROUP_NAME,
        "count_java_remote_schanged_which_slocal_e0c06b9532b67285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0c06b9532b67285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0c06b9532b67285)]
    fn native_e0c06b9532b67285(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0c06b9532b67285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0c06b9532b67285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0C06B9532B67285,
        GROUP_NAME,
        "count_rust_remote_schanged_which_slocal_e0c06b9532b67285"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0c06b9532b67285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0c06b9532b67285)]
    fn rust_e0c06b9532b67285(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0c06b9532b67285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0c06b9532b67285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0C06B9532B67285,
        GROUP_NAME,
        "count_rust_remote_schanged_which_slocal_e0c06b9532b67285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0c06b9532b67285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0c06b9532b67285)]
    fn reference_e0c06b9532b67285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0c06b9532b67285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd7510931511ca0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD7510931511CA0B,
        GROUP_NAME,
        "count_java_import_templates_guide_adoc_bd7510931511ca0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd7510931511ca0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd7510931511ca0b)]
    fn native_bd7510931511ca0b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd7510931511ca0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd7510931511ca0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD7510931511CA0B,
        GROUP_NAME,
        "count_rust_import_templates_guide_adoc_bd7510931511ca0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd7510931511ca0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd7510931511ca0b)]
    fn rust_bd7510931511ca0b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd7510931511ca0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd7510931511ca0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD7510931511CA0B,
        GROUP_NAME,
        "count_rust_import_templates_guide_adoc_bd7510931511ca0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd7510931511ca0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd7510931511ca0b)]
    fn reference_bd7510931511ca0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd7510931511ca0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_161e70947a99b117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_161E70947A99B117,
        GROUP_NAME,
        "count_java_ljava_nio_a_za_161e70947a99b117"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_161e70947a99b117)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_161e70947a99b117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_161e70947a99b117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_161e70947a99b117)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_161e70947a99b117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_161e70947a99b117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_161e70947a99b117)]
    #[bench::zero_run(args = (7usize), setup = setup_native_161e70947a99b117)]
    #[bench::space_run(args = (8usize), setup = setup_native_161e70947a99b117)]
    #[bench::newline_run(args = (9usize), setup = setup_native_161e70947a99b117)]
    #[bench::alternating(args = (10usize), setup = setup_native_161e70947a99b117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_161e70947a99b117)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_161e70947a99b117)]
    fn native_161e70947a99b117(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_161e70947a99b117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_161e70947a99b117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_161E70947A99B117,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_161e70947a99b117"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_161e70947a99b117)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_161e70947a99b117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_161e70947a99b117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_161e70947a99b117)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_161e70947a99b117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_161e70947a99b117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_161e70947a99b117)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_161e70947a99b117)]
    #[bench::space_run(args = (8usize), setup = setup_rust_161e70947a99b117)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_161e70947a99b117)]
    #[bench::alternating(args = (10usize), setup = setup_rust_161e70947a99b117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_161e70947a99b117)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_161e70947a99b117)]
    fn rust_161e70947a99b117(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_161e70947a99b117"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_161e70947a99b117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_161E70947A99B117,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_161e70947a99b117"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_161e70947a99b117)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_161e70947a99b117)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_161e70947a99b117)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_161e70947a99b117)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_161e70947a99b117)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_161e70947a99b117)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_161e70947a99b117)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_161e70947a99b117)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_161e70947a99b117)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_161e70947a99b117)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_161e70947a99b117)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_161e70947a99b117)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_161e70947a99b117)]
    fn reference_161e70947a99b117(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_161e70947a99b117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_064118a6b4453e2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_064118A6B4453E2A, GROUP_NAME, "count_rust_2_064118a6b4453e2a")]
    #[bench::empty(args = (0usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_064118a6b4453e2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_064118a6b4453e2a)]
    fn rust_064118a6b4453e2a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_064118a6b4453e2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_064118a6b4453e2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_064118A6B4453E2A,
        GROUP_NAME,
        "count_rust_2_064118a6b4453e2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_064118a6b4453e2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_064118a6b4453e2a)]
    fn reference_064118a6b4453e2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_064118a6b4453e2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cba03df50bae0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0CBA03DF50BAE0FB, GROUP_NAME, "count_java_w_0cba03df50bae0fb")]
    #[bench::empty(args = (0usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cba03df50bae0fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cba03df50bae0fb)]
    fn native_0cba03df50bae0fb(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cba03df50bae0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cba03df50bae0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0CBA03DF50BAE0FB, GROUP_NAME, "count_rust_w_0cba03df50bae0fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cba03df50bae0fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cba03df50bae0fb)]
    fn rust_0cba03df50bae0fb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cba03df50bae0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cba03df50bae0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CBA03DF50BAE0FB,
        GROUP_NAME,
        "count_rust_w_0cba03df50bae0fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cba03df50bae0fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cba03df50bae0fb)]
    fn reference_0cba03df50bae0fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cba03df50bae0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45267eaab5cf6fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45267EAAB5CF6FC3,
        GROUP_NAME,
        "count_rust_p_l_p_n_45267eaab5cf6fc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45267eaab5cf6fc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45267eaab5cf6fc3)]
    fn rust_45267eaab5cf6fc3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45267eaab5cf6fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45267eaab5cf6fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45267EAAB5CF6FC3,
        GROUP_NAME,
        "count_rust_p_l_p_n_45267eaab5cf6fc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45267eaab5cf6fc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45267eaab5cf6fc3)]
    fn reference_45267eaab5cf6fc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45267eaab5cf6fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fe1618c0ec9464e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FE1618C0EC9464E,
        GROUP_NAME,
        "count_rust_p_iswhite_space_4fe1618c0ec9464e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fe1618c0ec9464e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fe1618c0ec9464e)]
    fn rust_4fe1618c0ec9464e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fe1618c0ec9464e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fe1618c0ec9464e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FE1618C0EC9464E,
        GROUP_NAME,
        "count_rust_p_iswhite_space_4fe1618c0ec9464e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fe1618c0ec9464e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fe1618c0ec9464e)]
    fn reference_4fe1618c0ec9464e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fe1618c0ec9464e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87c95e781278b8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87C95E781278B8CB,
        GROUP_NAME,
        "count_java_a_z_d_87c95e781278b8cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87c95e781278b8cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87c95e781278b8cb)]
    fn native_87c95e781278b8cb(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87c95e781278b8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87c95e781278b8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_87C95E781278B8CB, GROUP_NAME, "count_rust_a_z_d_87c95e781278b8cb")]
    #[bench::empty(args = (0usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87c95e781278b8cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87c95e781278b8cb)]
    fn rust_87c95e781278b8cb(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87c95e781278b8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87c95e781278b8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87C95E781278B8CB,
        GROUP_NAME,
        "count_rust_a_z_d_87c95e781278b8cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87c95e781278b8cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87c95e781278b8cb)]
    fn reference_87c95e781278b8cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87c95e781278b8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb060e1e13348c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB060E1E13348C39,
        GROUP_NAME,
        "count_java_a_za_z0_9_cb060e1e13348c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb060e1e13348c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb060e1e13348c39)]
    fn native_cb060e1e13348c39(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb060e1e13348c39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb060e1e13348c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB060E1E13348C39,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cb060e1e13348c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb060e1e13348c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb060e1e13348c39)]
    fn rust_cb060e1e13348c39(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb060e1e13348c39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb060e1e13348c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB060E1E13348C39,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cb060e1e13348c39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb060e1e13348c39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb060e1e13348c39)]
    fn reference_cb060e1e13348c39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb060e1e13348c39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b868578fe06a368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0B868578FE06A368, GROUP_NAME, "count_rust_s_0b868578fe06a368")]
    #[bench::empty(args = (0usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b868578fe06a368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b868578fe06a368)]
    fn rust_0b868578fe06a368(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b868578fe06a368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b868578fe06a368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B868578FE06A368,
        GROUP_NAME,
        "count_rust_s_0b868578fe06a368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b868578fe06a368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b868578fe06a368)]
    fn reference_0b868578fe06a368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b868578fe06a368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f8529b0cfaa1a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F8529B0CFAA1A01, GROUP_NAME, "count_rust_p_l_3f8529b0cfaa1a01")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f8529b0cfaa1a01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f8529b0cfaa1a01)]
    fn rust_3f8529b0cfaa1a01(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f8529b0cfaa1a01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f8529b0cfaa1a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F8529B0CFAA1A01,
        GROUP_NAME,
        "count_rust_p_l_3f8529b0cfaa1a01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f8529b0cfaa1a01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f8529b0cfaa1a01)]
    fn reference_3f8529b0cfaa1a01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f8529b0cfaa1a01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b1f688aed90ffd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B1F688AED90FFD5,
        GROUP_NAME,
        "count_java_a_za_z_d_5b1f688aed90ffd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b1f688aed90ffd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b1f688aed90ffd5)]
    fn native_5b1f688aed90ffd5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b1f688aed90ffd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b1f688aed90ffd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B1F688AED90FFD5,
        GROUP_NAME,
        "count_rust_a_za_z_d_5b1f688aed90ffd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b1f688aed90ffd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b1f688aed90ffd5)]
    fn rust_5b1f688aed90ffd5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b1f688aed90ffd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b1f688aed90ffd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B1F688AED90FFD5,
        GROUP_NAME,
        "count_rust_a_za_z_d_5b1f688aed90ffd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b1f688aed90ffd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b1f688aed90ffd5)]
    fn reference_5b1f688aed90ffd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b1f688aed90ffd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff4798e8f09ca882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF4798E8F09CA882,
        GROUP_NAME,
        "count_java_p_l_p_n_ff4798e8f09ca882"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff4798e8f09ca882)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff4798e8f09ca882)]
    fn native_ff4798e8f09ca882(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff4798e8f09ca882"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff4798e8f09ca882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF4798E8F09CA882,
        GROUP_NAME,
        "count_rust_p_l_p_n_ff4798e8f09ca882"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff4798e8f09ca882)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff4798e8f09ca882)]
    fn rust_ff4798e8f09ca882(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff4798e8f09ca882"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff4798e8f09ca882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF4798E8F09CA882,
        GROUP_NAME,
        "count_rust_p_l_p_n_ff4798e8f09ca882"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff4798e8f09ca882)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff4798e8f09ca882)]
    fn reference_ff4798e8f09ca882(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff4798e8f09ca882"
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
                criterion::BenchmarkId::new(NATIVE_08BEC38468A1FCC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08bec38468a1fcc5(regime);
                    bencher.iter(|| native_08bec38468a1fcc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08BEC38468A1FCC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08bec38468a1fcc5(regime);
                    bencher.iter(|| rust_08bec38468a1fcc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08BEC38468A1FCC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08bec38468a1fcc5(regime);
                    bencher.iter(|| reference_08bec38468a1fcc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A2F4DD0367E3012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a2f4dd0367e3012(regime);
                    bencher.iter(|| native_2a2f4dd0367e3012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A2F4DD0367E3012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a2f4dd0367e3012(regime);
                    bencher.iter(|| rust_2a2f4dd0367e3012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A2F4DD0367E3012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a2f4dd0367e3012(regime);
                    bencher.iter(|| reference_2a2f4dd0367e3012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C6D5BBA8C30BB41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c6d5bba8c30bb41(regime);
                    bencher.iter(|| native_8c6d5bba8c30bb41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C6D5BBA8C30BB41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c6d5bba8c30bb41(regime);
                    bencher.iter(|| rust_8c6d5bba8c30bb41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C6D5BBA8C30BB41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c6d5bba8c30bb41(regime);
                    bencher.iter(|| reference_8c6d5bba8c30bb41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF1F3A1F675C7357.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef1f3a1f675c7357(regime);
                    bencher.iter(|| native_ef1f3a1f675c7357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF1F3A1F675C7357.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef1f3a1f675c7357(regime);
                    bencher.iter(|| rust_ef1f3a1f675c7357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF1F3A1F675C7357.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef1f3a1f675c7357(regime);
                    bencher.iter(|| reference_ef1f3a1f675c7357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_134C3FBB2C31D67C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_134c3fbb2c31d67c(regime);
                    bencher.iter(|| rust_134c3fbb2c31d67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_134C3FBB2C31D67C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_134c3fbb2c31d67c(regime);
                    bencher.iter(|| reference_134c3fbb2c31d67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0C06B9532B67285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0c06b9532b67285(regime);
                    bencher.iter(|| native_e0c06b9532b67285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0C06B9532B67285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0c06b9532b67285(regime);
                    bencher.iter(|| rust_e0c06b9532b67285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0C06B9532B67285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0c06b9532b67285(regime);
                    bencher.iter(|| reference_e0c06b9532b67285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD7510931511CA0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd7510931511ca0b(regime);
                    bencher.iter(|| native_bd7510931511ca0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD7510931511CA0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd7510931511ca0b(regime);
                    bencher.iter(|| rust_bd7510931511ca0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD7510931511CA0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd7510931511ca0b(regime);
                    bencher.iter(|| reference_bd7510931511ca0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_161E70947A99B117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_161e70947a99b117(regime);
                    bencher.iter(|| native_161e70947a99b117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_161E70947A99B117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_161e70947a99b117(regime);
                    bencher.iter(|| rust_161e70947a99b117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_161E70947A99B117.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_161e70947a99b117(regime);
                    bencher.iter(|| reference_161e70947a99b117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_064118A6B4453E2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_064118a6b4453e2a(regime);
                    bencher.iter(|| rust_064118a6b4453e2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_064118A6B4453E2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_064118a6b4453e2a(regime);
                    bencher.iter(|| reference_064118a6b4453e2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CBA03DF50BAE0FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cba03df50bae0fb(regime);
                    bencher.iter(|| native_0cba03df50bae0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CBA03DF50BAE0FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cba03df50bae0fb(regime);
                    bencher.iter(|| rust_0cba03df50bae0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CBA03DF50BAE0FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cba03df50bae0fb(regime);
                    bencher.iter(|| reference_0cba03df50bae0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45267EAAB5CF6FC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45267eaab5cf6fc3(regime);
                    bencher.iter(|| rust_45267eaab5cf6fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45267EAAB5CF6FC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45267eaab5cf6fc3(regime);
                    bencher.iter(|| reference_45267eaab5cf6fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FE1618C0EC9464E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fe1618c0ec9464e(regime);
                    bencher.iter(|| rust_4fe1618c0ec9464e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FE1618C0EC9464E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fe1618c0ec9464e(regime);
                    bencher.iter(|| reference_4fe1618c0ec9464e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87C95E781278B8CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87c95e781278b8cb(regime);
                    bencher.iter(|| native_87c95e781278b8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87C95E781278B8CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87c95e781278b8cb(regime);
                    bencher.iter(|| rust_87c95e781278b8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87C95E781278B8CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87c95e781278b8cb(regime);
                    bencher.iter(|| reference_87c95e781278b8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB060E1E13348C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb060e1e13348c39(regime);
                    bencher.iter(|| native_cb060e1e13348c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB060E1E13348C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb060e1e13348c39(regime);
                    bencher.iter(|| rust_cb060e1e13348c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB060E1E13348C39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb060e1e13348c39(regime);
                    bencher.iter(|| reference_cb060e1e13348c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B868578FE06A368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b868578fe06a368(regime);
                    bencher.iter(|| rust_0b868578fe06a368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B868578FE06A368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b868578fe06a368(regime);
                    bencher.iter(|| reference_0b868578fe06a368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F8529B0CFAA1A01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f8529b0cfaa1a01(regime);
                    bencher.iter(|| rust_3f8529b0cfaa1a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F8529B0CFAA1A01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f8529b0cfaa1a01(regime);
                    bencher.iter(|| reference_3f8529b0cfaa1a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B1F688AED90FFD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b1f688aed90ffd5(regime);
                    bencher.iter(|| native_5b1f688aed90ffd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B1F688AED90FFD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b1f688aed90ffd5(regime);
                    bencher.iter(|| rust_5b1f688aed90ffd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B1F688AED90FFD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b1f688aed90ffd5(regime);
                    bencher.iter(|| reference_5b1f688aed90ffd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF4798E8F09CA882.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff4798e8f09ca882(regime);
                    bencher.iter(|| native_ff4798e8f09ca882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF4798E8F09CA882.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff4798e8f09ca882(regime);
                    bencher.iter(|| rust_ff4798e8f09ca882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF4798E8F09CA882.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff4798e8f09ca882(regime);
                    bencher.iter(|| reference_ff4798e8f09ca882(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_08BEC38468A1FCC5 , RUST_08BEC38468A1FCC5 , REFERENCE_08BEC38468A1FCC5 , NATIVE_2A2F4DD0367E3012 , RUST_2A2F4DD0367E3012 , REFERENCE_2A2F4DD0367E3012 , NATIVE_8C6D5BBA8C30BB41 , RUST_8C6D5BBA8C30BB41 , REFERENCE_8C6D5BBA8C30BB41 , NATIVE_EF1F3A1F675C7357 , RUST_EF1F3A1F675C7357 , REFERENCE_EF1F3A1F675C7357 , RUST_134C3FBB2C31D67C , REFERENCE_134C3FBB2C31D67C , NATIVE_E0C06B9532B67285 , RUST_E0C06B9532B67285 , REFERENCE_E0C06B9532B67285 , NATIVE_BD7510931511CA0B , RUST_BD7510931511CA0B , REFERENCE_BD7510931511CA0B , NATIVE_161E70947A99B117 , RUST_161E70947A99B117 , REFERENCE_161E70947A99B117 , RUST_064118A6B4453E2A , REFERENCE_064118A6B4453E2A , NATIVE_0CBA03DF50BAE0FB , RUST_0CBA03DF50BAE0FB , REFERENCE_0CBA03DF50BAE0FB , RUST_45267EAAB5CF6FC3 , REFERENCE_45267EAAB5CF6FC3 , RUST_4FE1618C0EC9464E , REFERENCE_4FE1618C0EC9464E , NATIVE_87C95E781278B8CB , RUST_87C95E781278B8CB , REFERENCE_87C95E781278B8CB , NATIVE_CB060E1E13348C39 , RUST_CB060E1E13348C39 , REFERENCE_CB060E1E13348C39 , RUST_0B868578FE06A368 , REFERENCE_0B868578FE06A368 , RUST_3F8529B0CFAA1A01 , REFERENCE_3F8529B0CFAA1A01 , NATIVE_5B1F688AED90FFD5 , RUST_5B1F688AED90FFD5 , REFERENCE_5B1F688AED90FFD5 , NATIVE_FF4798E8F09CA882 , RUST_FF4798E8F09CA882 , REFERENCE_FF4798E8F09CA882] , } , } ,);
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
