//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_class_ascii_000";
regexity::regex!(Native0, "[0-9]}}", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[0-9]}}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "%([a-fA-F0-9][a-fA-F0-9])", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "%([a-fA-F0-9][a-fA-F0-9])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "' (C[12]) compile_id=", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "' (C[12]) compile_id=", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "~[a-z]", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "~[a-z]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{\\{[0-9]", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{\\{[0-9]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "doc[\\[.]", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "doc[\\[.]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\\[1-9]", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\\[1-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\[[IJDFSCB]", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\[[IJDFSCB]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "</[hH][eE][aA][dD]>", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "</[hH][eE][aA][dD]>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[|\\]", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[|\\]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[()%!^\"<>&|]", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[()%!^\"<>&|]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[:/?#@!$&()*+,;=\\[\\]\\\\{}%]", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[:/?#@!$&()*+,;=\\[\\]\\\\{}%]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\"<>^`{|}]", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\"<>^`{|}]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[:/?#@!$&()*+,;=\\[\\]\\\\]", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[:/?#@!$&()*+,;=\\[\\]\\\\]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\\[\\]:]", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\\[\\]:]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[/+*&?]", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[/+*&?]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[\\\\/*?\"<>| ,#:-]", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[\\\\/*?\"<>| ,#:-]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\[\\]]", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\[\\]]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[\\\\/*?\"<>| ,#:]", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[\\\\/*?\"<>| ,#:]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 5499usize,
        id: "ffae0c049a993c19",
        pattern: "[0-9]}}",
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
        index: 366usize,
        id: "cc52456ba3d304a3",
        pattern: "%([a-fA-F0-9][a-fA-F0-9])",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/Encode.java",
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
        index: 461usize,
        id: "331d991a51ceeafb",
        pattern: "' (C[12]) compile_id=",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/utils/LogCompilation/src/main/java/com/sun/hotspot/tools/compiler/LogCleanupReader.java",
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
        index: 13981usize,
        id: "0d22e67bd780fc19",
        pattern: "~[a-z]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/model/IdStrategy.java",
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
        index: 8525usize,
        id: "147ae1c785650edf",
        pattern: "\\{\\{[0-9]",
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
        index: 13217usize,
        id: "3bb60fa329f7ce76",
        pattern: "doc[\\[.]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/action/admin/cluster/stats/MappingStats.java",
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
        index: 7514usize,
        id: "9cda148c924ad6fe",
        pattern: "\\\\[1-9]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/json/src/com/intellij/json/json5/codeinsight/Json5JsonLiteralChecker.java",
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
        index: 7402usize,
        id: "dabe96ef16d3adbb",
        pattern: "\\[[IJDFSCB]",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/VarArgsProblems.java",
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
        index: 4280usize,
        id: "0a83fe885369176e",
        pattern: "</[hH][eE][aA][dD]>",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/util/BrowserHistoryHelper.java",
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
        index: 7462usize,
        id: "09b12ffea4831adf",
        pattern: "\\[|\\]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/SettingsMisc.java",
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
        index: 5389usize,
        id: "0e4106c4a8fb911e",
        pattern: "[()%!^\"<>&|]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/os/WindowsUtil.java",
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
        index: 5528usize,
        id: "20d179647eee468a",
        pattern: "[:/?#@!$&()*+,;=\\[\\]\\\\{}%]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi-private/src/main/java/org/keycloak/utils/ReservedCharValidator.java",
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
        index: 5336usize,
        id: "4e6d92c3839d2281",
        pattern: "[\"<>^`{|}]",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/HttpUrl.kt",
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
        index: 5527usize,
        id: "59720777babdf097",
        pattern: "[:/?#@!$&()*+,;=\\[\\]\\\\]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi-private/src/main/java/org/keycloak/utils/ReservedCharValidator.java",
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
        index: 5640usize,
        id: "94a96348e4a3f7c1",
        pattern: "[\\[\\]:]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/locator/InetAddressAndPort.java",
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
        index: 5464usize,
        id: "9b9942c9296060cc",
        pattern: "[/+*&?]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectKey.java",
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
        index: 5651usize,
        id: "a4d5bbdc2b9cda83",
        pattern: "[\\\\/*?\"<>| ,#:-]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/cluster/metadata/DataStream.java",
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
        index: 5643usize,
        id: "aabfd29d4c72071f",
        pattern: "[\\[\\]]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/rest/admin-v2/services/src/main/java/org/keycloak/admin/internal/openapi/JavaDocExampleGenerator.java",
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
        index: 5652usize,
        id: "e9c3ecc9c66d8d3c",
        pattern: "[\\\\/*?\"<>| ,#:]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/cluster/metadata/DataStream.java",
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
];
mod measurements {
    use super::*;
    fn setup_rust_ffae0c049a993c19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFAE0C049A993C19, GROUP_NAME, "count_rust_0_9_ffae0c049a993c19")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffae0c049a993c19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffae0c049a993c19)]
    fn rust_ffae0c049a993c19(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffae0c049a993c19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffae0c049a993c19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFAE0C049A993C19,
        GROUP_NAME,
        "count_rust_0_9_ffae0c049a993c19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffae0c049a993c19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffae0c049a993c19)]
    fn reference_ffae0c049a993c19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffae0c049a993c19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc52456ba3d304a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC52456BA3D304A3,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_cc52456ba3d304a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc52456ba3d304a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc52456ba3d304a3)]
    fn rust_cc52456ba3d304a3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc52456ba3d304a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc52456ba3d304a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC52456BA3D304A3,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_cc52456ba3d304a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc52456ba3d304a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc52456ba3d304a3)]
    fn reference_cc52456ba3d304a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc52456ba3d304a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_331d991a51ceeafb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_331D991A51CEEAFB,
        GROUP_NAME,
        "count_rust_c_12_compile_id_331d991a51ceeafb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_331d991a51ceeafb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_331d991a51ceeafb)]
    fn rust_331d991a51ceeafb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_331d991a51ceeafb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_331d991a51ceeafb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_331D991A51CEEAFB,
        GROUP_NAME,
        "count_rust_c_12_compile_id_331d991a51ceeafb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_331d991a51ceeafb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_331d991a51ceeafb)]
    fn reference_331d991a51ceeafb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_331d991a51ceeafb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d22e67bd780fc19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0D22E67BD780FC19, GROUP_NAME, "count_rust_a_z_0d22e67bd780fc19")]
    #[bench::empty(args = (0usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d22e67bd780fc19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d22e67bd780fc19)]
    fn rust_0d22e67bd780fc19(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d22e67bd780fc19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d22e67bd780fc19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D22E67BD780FC19,
        GROUP_NAME,
        "count_rust_a_z_0d22e67bd780fc19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d22e67bd780fc19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d22e67bd780fc19)]
    fn reference_0d22e67bd780fc19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d22e67bd780fc19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_147ae1c785650edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_147AE1C785650EDF, GROUP_NAME, "count_rust_0_9_147ae1c785650edf")]
    #[bench::empty(args = (0usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_147ae1c785650edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_147ae1c785650edf)]
    fn rust_147ae1c785650edf(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_147ae1c785650edf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_147ae1c785650edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_147AE1C785650EDF,
        GROUP_NAME,
        "count_rust_0_9_147ae1c785650edf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_147ae1c785650edf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_147ae1c785650edf)]
    fn reference_147ae1c785650edf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_147ae1c785650edf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bb60fa329f7ce76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BB60FA329F7CE76, GROUP_NAME, "count_rust_doc_3bb60fa329f7ce76")]
    #[bench::empty(args = (0usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bb60fa329f7ce76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bb60fa329f7ce76)]
    fn rust_3bb60fa329f7ce76(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bb60fa329f7ce76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bb60fa329f7ce76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BB60FA329F7CE76,
        GROUP_NAME,
        "count_rust_doc_3bb60fa329f7ce76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bb60fa329f7ce76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bb60fa329f7ce76)]
    fn reference_3bb60fa329f7ce76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bb60fa329f7ce76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cda148c924ad6fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CDA148C924AD6FE, GROUP_NAME, "count_rust_1_9_9cda148c924ad6fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cda148c924ad6fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cda148c924ad6fe)]
    fn rust_9cda148c924ad6fe(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cda148c924ad6fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cda148c924ad6fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CDA148C924AD6FE,
        GROUP_NAME,
        "count_rust_1_9_9cda148c924ad6fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cda148c924ad6fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cda148c924ad6fe)]
    fn reference_9cda148c924ad6fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cda148c924ad6fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dabe96ef16d3adbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DABE96EF16D3ADBB,
        GROUP_NAME,
        "count_rust_ijdfscb_dabe96ef16d3adbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dabe96ef16d3adbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dabe96ef16d3adbb)]
    fn rust_dabe96ef16d3adbb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dabe96ef16d3adbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dabe96ef16d3adbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DABE96EF16D3ADBB,
        GROUP_NAME,
        "count_rust_ijdfscb_dabe96ef16d3adbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dabe96ef16d3adbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dabe96ef16d3adbb)]
    fn reference_dabe96ef16d3adbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dabe96ef16d3adbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a83fe885369176e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A83FE885369176E,
        GROUP_NAME,
        "count_rust_hh_ee_aa_dd_0a83fe885369176e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a83fe885369176e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a83fe885369176e)]
    fn rust_0a83fe885369176e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a83fe885369176e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a83fe885369176e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A83FE885369176E,
        GROUP_NAME,
        "count_rust_hh_ee_aa_dd_0a83fe885369176e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a83fe885369176e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a83fe885369176e)]
    fn reference_0a83fe885369176e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a83fe885369176e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09b12ffea4831adf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09B12FFEA4831ADF,
        GROUP_NAME,
        "count_rust_pattern_09b12ffea4831adf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09b12ffea4831adf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09b12ffea4831adf)]
    fn rust_09b12ffea4831adf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09b12ffea4831adf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09b12ffea4831adf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09B12FFEA4831ADF,
        GROUP_NAME,
        "count_rust_pattern_09b12ffea4831adf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09b12ffea4831adf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09b12ffea4831adf)]
    fn reference_09b12ffea4831adf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09b12ffea4831adf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e4106c4a8fb911e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E4106C4A8FB911E,
        GROUP_NAME,
        "count_rust_pattern_0e4106c4a8fb911e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e4106c4a8fb911e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e4106c4a8fb911e)]
    fn rust_0e4106c4a8fb911e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e4106c4a8fb911e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e4106c4a8fb911e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E4106C4A8FB911E,
        GROUP_NAME,
        "count_rust_pattern_0e4106c4a8fb911e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e4106c4a8fb911e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e4106c4a8fb911e)]
    fn reference_0e4106c4a8fb911e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e4106c4a8fb911e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20d179647eee468a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20D179647EEE468A,
        GROUP_NAME,
        "count_rust_pattern_20d179647eee468a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20d179647eee468a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20d179647eee468a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20d179647eee468a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20d179647eee468a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20d179647eee468a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20d179647eee468a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20d179647eee468a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20d179647eee468a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20d179647eee468a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20d179647eee468a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20d179647eee468a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20d179647eee468a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20d179647eee468a)]
    fn rust_20d179647eee468a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20d179647eee468a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20d179647eee468a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20D179647EEE468A,
        GROUP_NAME,
        "count_rust_pattern_20d179647eee468a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20d179647eee468a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20d179647eee468a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20d179647eee468a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20d179647eee468a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20d179647eee468a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20d179647eee468a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20d179647eee468a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20d179647eee468a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20d179647eee468a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20d179647eee468a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20d179647eee468a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20d179647eee468a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20d179647eee468a)]
    fn reference_20d179647eee468a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20d179647eee468a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e6d92c3839d2281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E6D92C3839D2281,
        GROUP_NAME,
        "count_rust_pattern_4e6d92c3839d2281"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e6d92c3839d2281)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e6d92c3839d2281)]
    fn rust_4e6d92c3839d2281(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e6d92c3839d2281"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e6d92c3839d2281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E6D92C3839D2281,
        GROUP_NAME,
        "count_rust_pattern_4e6d92c3839d2281"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e6d92c3839d2281)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e6d92c3839d2281)]
    fn reference_4e6d92c3839d2281(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e6d92c3839d2281"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59720777babdf097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59720777BABDF097,
        GROUP_NAME,
        "count_rust_pattern_59720777babdf097"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59720777babdf097)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59720777babdf097)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59720777babdf097)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59720777babdf097)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59720777babdf097)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59720777babdf097)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59720777babdf097)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59720777babdf097)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59720777babdf097)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59720777babdf097)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59720777babdf097)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59720777babdf097)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59720777babdf097)]
    fn rust_59720777babdf097(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59720777babdf097"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59720777babdf097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59720777BABDF097,
        GROUP_NAME,
        "count_rust_pattern_59720777babdf097"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59720777babdf097)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59720777babdf097)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59720777babdf097)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59720777babdf097)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59720777babdf097)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59720777babdf097)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59720777babdf097)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59720777babdf097)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59720777babdf097)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59720777babdf097)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59720777babdf097)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59720777babdf097)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59720777babdf097)]
    fn reference_59720777babdf097(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59720777babdf097"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94a96348e4a3f7c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94A96348E4A3F7C1,
        GROUP_NAME,
        "count_rust_pattern_94a96348e4a3f7c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94a96348e4a3f7c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94a96348e4a3f7c1)]
    fn rust_94a96348e4a3f7c1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94a96348e4a3f7c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94a96348e4a3f7c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94A96348E4A3F7C1,
        GROUP_NAME,
        "count_rust_pattern_94a96348e4a3f7c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94a96348e4a3f7c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94a96348e4a3f7c1)]
    fn reference_94a96348e4a3f7c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94a96348e4a3f7c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b9942c9296060cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B9942C9296060CC,
        GROUP_NAME,
        "count_rust_pattern_9b9942c9296060cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b9942c9296060cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b9942c9296060cc)]
    fn rust_9b9942c9296060cc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b9942c9296060cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b9942c9296060cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B9942C9296060CC,
        GROUP_NAME,
        "count_rust_pattern_9b9942c9296060cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b9942c9296060cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b9942c9296060cc)]
    fn reference_9b9942c9296060cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b9942c9296060cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4d5bbdc2b9cda83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4D5BBDC2B9CDA83,
        GROUP_NAME,
        "count_rust_pattern_a4d5bbdc2b9cda83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4d5bbdc2b9cda83)]
    fn rust_a4d5bbdc2b9cda83(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4d5bbdc2b9cda83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4d5bbdc2b9cda83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4D5BBDC2B9CDA83,
        GROUP_NAME,
        "count_rust_pattern_a4d5bbdc2b9cda83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4d5bbdc2b9cda83)]
    fn reference_a4d5bbdc2b9cda83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4d5bbdc2b9cda83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aabfd29d4c72071f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AABFD29D4C72071F,
        GROUP_NAME,
        "count_rust_pattern_aabfd29d4c72071f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aabfd29d4c72071f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aabfd29d4c72071f)]
    fn rust_aabfd29d4c72071f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aabfd29d4c72071f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aabfd29d4c72071f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AABFD29D4C72071F,
        GROUP_NAME,
        "count_rust_pattern_aabfd29d4c72071f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aabfd29d4c72071f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aabfd29d4c72071f)]
    fn reference_aabfd29d4c72071f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aabfd29d4c72071f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9c3ecc9c66d8d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9C3ECC9C66D8D3C,
        GROUP_NAME,
        "count_rust_pattern_e9c3ecc9c66d8d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9c3ecc9c66d8d3c)]
    fn rust_e9c3ecc9c66d8d3c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9c3ecc9c66d8d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9c3ecc9c66d8d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9C3ECC9C66D8D3C,
        GROUP_NAME,
        "count_rust_pattern_e9c3ecc9c66d8d3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9c3ecc9c66d8d3c)]
    fn reference_e9c3ecc9c66d8d3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9c3ecc9c66d8d3c"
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
                criterion::BenchmarkId::new(RUST_FFAE0C049A993C19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffae0c049a993c19(regime);
                    bencher.iter(|| rust_ffae0c049a993c19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFAE0C049A993C19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffae0c049a993c19(regime);
                    bencher.iter(|| reference_ffae0c049a993c19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC52456BA3D304A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc52456ba3d304a3(regime);
                    bencher.iter(|| rust_cc52456ba3d304a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC52456BA3D304A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc52456ba3d304a3(regime);
                    bencher.iter(|| reference_cc52456ba3d304a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_331D991A51CEEAFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_331d991a51ceeafb(regime);
                    bencher.iter(|| rust_331d991a51ceeafb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_331D991A51CEEAFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_331d991a51ceeafb(regime);
                    bencher.iter(|| reference_331d991a51ceeafb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D22E67BD780FC19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d22e67bd780fc19(regime);
                    bencher.iter(|| rust_0d22e67bd780fc19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D22E67BD780FC19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d22e67bd780fc19(regime);
                    bencher.iter(|| reference_0d22e67bd780fc19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_147AE1C785650EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_147ae1c785650edf(regime);
                    bencher.iter(|| rust_147ae1c785650edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_147AE1C785650EDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_147ae1c785650edf(regime);
                    bencher.iter(|| reference_147ae1c785650edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BB60FA329F7CE76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bb60fa329f7ce76(regime);
                    bencher.iter(|| rust_3bb60fa329f7ce76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BB60FA329F7CE76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bb60fa329f7ce76(regime);
                    bencher.iter(|| reference_3bb60fa329f7ce76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CDA148C924AD6FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cda148c924ad6fe(regime);
                    bencher.iter(|| rust_9cda148c924ad6fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CDA148C924AD6FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cda148c924ad6fe(regime);
                    bencher.iter(|| reference_9cda148c924ad6fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DABE96EF16D3ADBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dabe96ef16d3adbb(regime);
                    bencher.iter(|| rust_dabe96ef16d3adbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DABE96EF16D3ADBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dabe96ef16d3adbb(regime);
                    bencher.iter(|| reference_dabe96ef16d3adbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A83FE885369176E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a83fe885369176e(regime);
                    bencher.iter(|| rust_0a83fe885369176e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A83FE885369176E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a83fe885369176e(regime);
                    bencher.iter(|| reference_0a83fe885369176e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09B12FFEA4831ADF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09b12ffea4831adf(regime);
                    bencher.iter(|| rust_09b12ffea4831adf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09B12FFEA4831ADF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09b12ffea4831adf(regime);
                    bencher.iter(|| reference_09b12ffea4831adf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E4106C4A8FB911E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e4106c4a8fb911e(regime);
                    bencher.iter(|| rust_0e4106c4a8fb911e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E4106C4A8FB911E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e4106c4a8fb911e(regime);
                    bencher.iter(|| reference_0e4106c4a8fb911e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20D179647EEE468A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20d179647eee468a(regime);
                    bencher.iter(|| rust_20d179647eee468a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20D179647EEE468A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20d179647eee468a(regime);
                    bencher.iter(|| reference_20d179647eee468a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E6D92C3839D2281.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e6d92c3839d2281(regime);
                    bencher.iter(|| rust_4e6d92c3839d2281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E6D92C3839D2281.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e6d92c3839d2281(regime);
                    bencher.iter(|| reference_4e6d92c3839d2281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59720777BABDF097.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59720777babdf097(regime);
                    bencher.iter(|| rust_59720777babdf097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59720777BABDF097.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59720777babdf097(regime);
                    bencher.iter(|| reference_59720777babdf097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94A96348E4A3F7C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94a96348e4a3f7c1(regime);
                    bencher.iter(|| rust_94a96348e4a3f7c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94A96348E4A3F7C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94a96348e4a3f7c1(regime);
                    bencher.iter(|| reference_94a96348e4a3f7c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B9942C9296060CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b9942c9296060cc(regime);
                    bencher.iter(|| rust_9b9942c9296060cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B9942C9296060CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b9942c9296060cc(regime);
                    bencher.iter(|| reference_9b9942c9296060cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4D5BBDC2B9CDA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4d5bbdc2b9cda83(regime);
                    bencher.iter(|| rust_a4d5bbdc2b9cda83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4D5BBDC2B9CDA83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4d5bbdc2b9cda83(regime);
                    bencher.iter(|| reference_a4d5bbdc2b9cda83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AABFD29D4C72071F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aabfd29d4c72071f(regime);
                    bencher.iter(|| rust_aabfd29d4c72071f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AABFD29D4C72071F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aabfd29d4c72071f(regime);
                    bencher.iter(|| reference_aabfd29d4c72071f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9C3ECC9C66D8D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9c3ecc9c66d8d3c(regime);
                    bencher.iter(|| rust_e9c3ecc9c66d8d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9C3ECC9C66D8D3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9c3ecc9c66d8d3c(regime);
                    bencher.iter(|| reference_e9c3ecc9c66d8d3c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_FFAE0C049A993C19 , REFERENCE_FFAE0C049A993C19 , RUST_CC52456BA3D304A3 , REFERENCE_CC52456BA3D304A3 , RUST_331D991A51CEEAFB , REFERENCE_331D991A51CEEAFB , RUST_0D22E67BD780FC19 , REFERENCE_0D22E67BD780FC19 , RUST_147AE1C785650EDF , REFERENCE_147AE1C785650EDF , RUST_3BB60FA329F7CE76 , REFERENCE_3BB60FA329F7CE76 , RUST_9CDA148C924AD6FE , REFERENCE_9CDA148C924AD6FE , RUST_DABE96EF16D3ADBB , REFERENCE_DABE96EF16D3ADBB , RUST_0A83FE885369176E , REFERENCE_0A83FE885369176E , RUST_09B12FFEA4831ADF , REFERENCE_09B12FFEA4831ADF , RUST_0E4106C4A8FB911E , REFERENCE_0E4106C4A8FB911E , RUST_20D179647EEE468A , REFERENCE_20D179647EEE468A , RUST_4E6D92C3839D2281 , REFERENCE_4E6D92C3839D2281 , RUST_59720777BABDF097 , REFERENCE_59720777BABDF097 , RUST_94A96348E4A3F7C1 , REFERENCE_94A96348E4A3F7C1 , RUST_9B9942C9296060CC , REFERENCE_9B9942C9296060CC , RUST_A4D5BBDC2B9CDA83 , REFERENCE_A4D5BBDC2B9CDA83 , RUST_AABFD29D4C72071F , REFERENCE_AABFD29D4C72071F , RUST_E9C3ECC9C66D8D3C , REFERENCE_E9C3ECC9C66D8D3C] , } , } ,);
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
