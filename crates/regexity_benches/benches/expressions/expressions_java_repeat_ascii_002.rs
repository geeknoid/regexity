//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_ascii_002";
regexity::regex!(Native0, "[ \t\r\n]+", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[ \t\r\n]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[a-zA-Z0-9\\-_\\$]+", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[a-zA-Z0-9\\-_\\$]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[\\x21\\x23-\\x5B\\x5D-\\x7E]+", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[\\x21\\x23-\\x5B\\x5D-\\x7E]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?:\\[\\])+", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?:\\[\\])+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[0-9a-z]{5}", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[0-9a-z]{5}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[0-9A-Za-z_-]{22}", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[0-9A-Za-z_-]{22}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[a-zA-Z]{2,20}", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[a-zA-Z]{2,20}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[a-fA-F0-9]{7,64}", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[a-fA-F0-9]{7,64}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[a-f0-9]{32}", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[a-f0-9]{32}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[a-z0-9]{24}", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[a-z0-9]{24}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[a-zA-Z0-9-_#]*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[a-zA-Z0-9-_#]*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[$a-zA-Z0-9._-]*", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[$a-zA-Z0-9._-]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[a-zA-Z0-9-_]*", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[a-zA-Z0-9-_]*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[a-zA-Z0-9-._ ]*", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[a-zA-Z0-9-._ ]*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[a-z0-9-._]*", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[a-z0-9-._]*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[a-zA-Z0-9%=&.\\-]*", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[a-zA-Z0-9%=&.\\-]*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[0-9A-Za-z_.]*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[0-9A-Za-z_.]*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 5281usize,
        id: "f634c6785e918d8e",
        pattern: "[ \t\r\n]+",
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
        index: 6156usize,
        id: "f8a4ea63018881f8",
        pattern: "[a-zA-Z0-9\\-_\\$]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 5836usize,
        id: "fd4841d80fb0eb00",
        pattern: "[\\x21\\x23-\\x5B\\x5D-\\x7E]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/resources/admin/ClientScopeResource.java",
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
        index: 992usize,
        id: "c58a3c56bc6b946c",
        pattern: "(?:\\[\\])+",
        engine: "Java Pattern",
        url: "https://github.com/apache/commons-lang/blob/e073d5dc20ab6e011a59eefda83bc3a43a83dc4b/src/main/java/org/apache/commons/lang3/ClassUtils.java",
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
        index: 5519usize,
        id: "1286a961fc51155a",
        pattern: "[0-9a-z]{5}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/resources/ThemeResource.java",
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
        index: 5488usize,
        id: "7c67799a8d48cdf7",
        pattern: "[0-9A-Za-z_-]{22}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/jpa/src/main/java/org/keycloak/storage/jpa/KeyUtils.java",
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
        index: 6181usize,
        id: "d09b7074bcac76c9",
        pattern: "[a-zA-Z]{2,20}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 6127usize,
        id: "d800e1040b7a9dd0",
        pattern: "[a-fA-F0-9]{7,64}",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/GitUtil.java",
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
        index: 6126usize,
        id: "e87f6707acd0521c",
        pattern: "[a-f0-9]{32}",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/apitoken/ApiTokenStore.java",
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
        index: 6139usize,
        id: "feece0c2a4d4566d",
        pattern: "[a-z0-9]{24}",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/tasks/tasks-core/src/com/intellij/tasks/trello/TrelloUtil.java",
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
        index: 6150usize,
        id: "339a8d1d4852b6ca",
        pattern: "[a-zA-Z0-9-_#]*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/FolderTheme.java",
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
        index: 5354usize,
        id: "54e9ce6f4652c781",
        pattern: "[$a-zA-Z0-9._-]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/ConfigCommand.java",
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
        index: 6152usize,
        id: "721d783fa0b5fe3f",
        pattern: "[a-zA-Z0-9-_]*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 6149usize,
        id: "82da263129e0e3b3",
        pattern: "[a-zA-Z0-9-._ ]*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 6132usize,
        id: "c3cf1be712b133fb",
        pattern: "[a-z0-9-._]*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 6148usize,
        id: "c5c4a44b19ce180e",
        pattern: "[a-zA-Z0-9%=&.\\-]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/http/ProfileOutputServlet.java",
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
        index: 5489usize,
        id: "ea06589e905d8402",
        pattern: "[0-9A-Za-z_.]*",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-websocket/src/main/java/org/springframework/web/socket/sockjs/transport/handler/AbstractHttpSendingTransportHandler.java",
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
];
mod measurements {
    use super::*;
    fn setup_rust_f634c6785e918d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F634C6785E918D8E,
        GROUP_NAME,
        "count_rust_pattern_f634c6785e918d8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f634c6785e918d8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f634c6785e918d8e)]
    fn rust_f634c6785e918d8e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f634c6785e918d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f634c6785e918d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F634C6785E918D8E,
        GROUP_NAME,
        "count_rust_pattern_f634c6785e918d8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f634c6785e918d8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f634c6785e918d8e)]
    fn reference_f634c6785e918d8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f634c6785e918d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8a4ea63018881f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8A4EA63018881F8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8a4ea63018881f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8a4ea63018881f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8a4ea63018881f8)]
    fn rust_f8a4ea63018881f8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8a4ea63018881f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8a4ea63018881f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8A4EA63018881F8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8a4ea63018881f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8a4ea63018881f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8a4ea63018881f8)]
    fn reference_f8a4ea63018881f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8a4ea63018881f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd4841d80fb0eb00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD4841D80FB0EB00,
        GROUP_NAME,
        "count_rust_x21_x23_x5b_x5d_fd4841d80fb0eb00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd4841d80fb0eb00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd4841d80fb0eb00)]
    fn rust_fd4841d80fb0eb00(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd4841d80fb0eb00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd4841d80fb0eb00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD4841D80FB0EB00,
        GROUP_NAME,
        "count_rust_x21_x23_x5b_x5d_fd4841d80fb0eb00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd4841d80fb0eb00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd4841d80fb0eb00)]
    fn reference_fd4841d80fb0eb00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd4841d80fb0eb00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c58a3c56bc6b946c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C58A3C56BC6B946C,
        GROUP_NAME,
        "count_rust_pattern_c58a3c56bc6b946c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c58a3c56bc6b946c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c58a3c56bc6b946c)]
    fn rust_c58a3c56bc6b946c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c58a3c56bc6b946c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c58a3c56bc6b946c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C58A3C56BC6B946C,
        GROUP_NAME,
        "count_rust_pattern_c58a3c56bc6b946c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c58a3c56bc6b946c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c58a3c56bc6b946c)]
    fn reference_c58a3c56bc6b946c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c58a3c56bc6b946c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1286a961fc51155a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1286A961FC51155A,
        GROUP_NAME,
        "count_rust_0_9a_z_5_1286a961fc51155a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1286a961fc51155a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1286a961fc51155a)]
    fn rust_1286a961fc51155a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1286a961fc51155a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1286a961fc51155a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1286A961FC51155A,
        GROUP_NAME,
        "count_rust_0_9a_z_5_1286a961fc51155a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1286a961fc51155a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1286a961fc51155a)]
    fn reference_1286a961fc51155a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1286a961fc51155a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c67799a8d48cdf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C67799A8D48CDF7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7c67799a8d48cdf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c67799a8d48cdf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c67799a8d48cdf7)]
    fn rust_7c67799a8d48cdf7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c67799a8d48cdf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c67799a8d48cdf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C67799A8D48CDF7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7c67799a8d48cdf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c67799a8d48cdf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c67799a8d48cdf7)]
    fn reference_7c67799a8d48cdf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c67799a8d48cdf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d09b7074bcac76c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D09B7074BCAC76C9,
        GROUP_NAME,
        "count_rust_a_za_z_2_d09b7074bcac76c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d09b7074bcac76c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d09b7074bcac76c9)]
    fn rust_d09b7074bcac76c9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d09b7074bcac76c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d09b7074bcac76c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D09B7074BCAC76C9,
        GROUP_NAME,
        "count_rust_a_za_z_2_d09b7074bcac76c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d09b7074bcac76c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d09b7074bcac76c9)]
    fn reference_d09b7074bcac76c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d09b7074bcac76c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d800e1040b7a9dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D800E1040B7A9DD0,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d800e1040b7a9dd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d800e1040b7a9dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d800e1040b7a9dd0)]
    fn rust_d800e1040b7a9dd0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d800e1040b7a9dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d800e1040b7a9dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D800E1040B7A9DD0,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d800e1040b7a9dd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d800e1040b7a9dd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d800e1040b7a9dd0)]
    fn reference_d800e1040b7a9dd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d800e1040b7a9dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e87f6707acd0521c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E87F6707ACD0521C,
        GROUP_NAME,
        "count_rust_a_f0_9_32_e87f6707acd0521c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e87f6707acd0521c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e87f6707acd0521c)]
    fn rust_e87f6707acd0521c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e87f6707acd0521c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e87f6707acd0521c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E87F6707ACD0521C,
        GROUP_NAME,
        "count_rust_a_f0_9_32_e87f6707acd0521c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e87f6707acd0521c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e87f6707acd0521c)]
    fn reference_e87f6707acd0521c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e87f6707acd0521c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_feece0c2a4d4566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEECE0C2A4D4566D,
        GROUP_NAME,
        "count_rust_a_z0_9_24_feece0c2a4d4566d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_feece0c2a4d4566d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_feece0c2a4d4566d)]
    fn rust_feece0c2a4d4566d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_feece0c2a4d4566d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_feece0c2a4d4566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEECE0C2A4D4566D,
        GROUP_NAME,
        "count_rust_a_z0_9_24_feece0c2a4d4566d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_feece0c2a4d4566d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_feece0c2a4d4566d)]
    fn reference_feece0c2a4d4566d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_feece0c2a4d4566d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_339a8d1d4852b6ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_339A8D1D4852B6CA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_339a8d1d4852b6ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_339a8d1d4852b6ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_339a8d1d4852b6ca)]
    fn rust_339a8d1d4852b6ca(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_339a8d1d4852b6ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_339a8d1d4852b6ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_339A8D1D4852B6CA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_339a8d1d4852b6ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_339a8d1d4852b6ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_339a8d1d4852b6ca)]
    fn reference_339a8d1d4852b6ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_339a8d1d4852b6ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54e9ce6f4652c781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54E9CE6F4652C781,
        GROUP_NAME,
        "count_rust_a_za_z0_9_54e9ce6f4652c781"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54e9ce6f4652c781)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54e9ce6f4652c781)]
    fn rust_54e9ce6f4652c781(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54e9ce6f4652c781"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54e9ce6f4652c781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54E9CE6F4652C781,
        GROUP_NAME,
        "count_rust_a_za_z0_9_54e9ce6f4652c781"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54e9ce6f4652c781)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54e9ce6f4652c781)]
    fn reference_54e9ce6f4652c781(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54e9ce6f4652c781"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_721d783fa0b5fe3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_721D783FA0B5FE3F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_721d783fa0b5fe3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_721d783fa0b5fe3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_721d783fa0b5fe3f)]
    fn rust_721d783fa0b5fe3f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_721d783fa0b5fe3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_721d783fa0b5fe3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_721D783FA0B5FE3F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_721d783fa0b5fe3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_721d783fa0b5fe3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_721d783fa0b5fe3f)]
    fn reference_721d783fa0b5fe3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_721d783fa0b5fe3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82da263129e0e3b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82DA263129E0E3B3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_82da263129e0e3b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82da263129e0e3b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82da263129e0e3b3)]
    fn rust_82da263129e0e3b3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82da263129e0e3b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82da263129e0e3b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82DA263129E0E3B3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_82da263129e0e3b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82da263129e0e3b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82da263129e0e3b3)]
    fn reference_82da263129e0e3b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82da263129e0e3b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3cf1be712b133fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3CF1BE712B133FB,
        GROUP_NAME,
        "count_rust_a_z0_9_c3cf1be712b133fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3cf1be712b133fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3cf1be712b133fb)]
    fn rust_c3cf1be712b133fb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3cf1be712b133fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3cf1be712b133fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3CF1BE712B133FB,
        GROUP_NAME,
        "count_rust_a_z0_9_c3cf1be712b133fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3cf1be712b133fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3cf1be712b133fb)]
    fn reference_c3cf1be712b133fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3cf1be712b133fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5c4a44b19ce180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5C4A44B19CE180E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c5c4a44b19ce180e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5c4a44b19ce180e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5c4a44b19ce180e)]
    fn rust_c5c4a44b19ce180e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5c4a44b19ce180e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5c4a44b19ce180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5C4A44B19CE180E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c5c4a44b19ce180e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5c4a44b19ce180e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5c4a44b19ce180e)]
    fn reference_c5c4a44b19ce180e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5c4a44b19ce180e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea06589e905d8402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA06589E905D8402,
        GROUP_NAME,
        "count_rust_0_9a_za_z_ea06589e905d8402"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea06589e905d8402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea06589e905d8402)]
    fn rust_ea06589e905d8402(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea06589e905d8402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea06589e905d8402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA06589E905D8402,
        GROUP_NAME,
        "count_rust_0_9a_za_z_ea06589e905d8402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea06589e905d8402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea06589e905d8402)]
    fn reference_ea06589e905d8402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea06589e905d8402"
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
                criterion::BenchmarkId::new(RUST_F634C6785E918D8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f634c6785e918d8e(regime);
                    bencher.iter(|| rust_f634c6785e918d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F634C6785E918D8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f634c6785e918d8e(regime);
                    bencher.iter(|| reference_f634c6785e918d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8A4EA63018881F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8a4ea63018881f8(regime);
                    bencher.iter(|| rust_f8a4ea63018881f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8A4EA63018881F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8a4ea63018881f8(regime);
                    bencher.iter(|| reference_f8a4ea63018881f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD4841D80FB0EB00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd4841d80fb0eb00(regime);
                    bencher.iter(|| rust_fd4841d80fb0eb00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD4841D80FB0EB00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd4841d80fb0eb00(regime);
                    bencher.iter(|| reference_fd4841d80fb0eb00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C58A3C56BC6B946C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c58a3c56bc6b946c(regime);
                    bencher.iter(|| rust_c58a3c56bc6b946c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C58A3C56BC6B946C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c58a3c56bc6b946c(regime);
                    bencher.iter(|| reference_c58a3c56bc6b946c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1286A961FC51155A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1286a961fc51155a(regime);
                    bencher.iter(|| rust_1286a961fc51155a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1286A961FC51155A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1286a961fc51155a(regime);
                    bencher.iter(|| reference_1286a961fc51155a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C67799A8D48CDF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c67799a8d48cdf7(regime);
                    bencher.iter(|| rust_7c67799a8d48cdf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C67799A8D48CDF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c67799a8d48cdf7(regime);
                    bencher.iter(|| reference_7c67799a8d48cdf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D09B7074BCAC76C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d09b7074bcac76c9(regime);
                    bencher.iter(|| rust_d09b7074bcac76c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D09B7074BCAC76C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d09b7074bcac76c9(regime);
                    bencher.iter(|| reference_d09b7074bcac76c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D800E1040B7A9DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d800e1040b7a9dd0(regime);
                    bencher.iter(|| rust_d800e1040b7a9dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D800E1040B7A9DD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d800e1040b7a9dd0(regime);
                    bencher.iter(|| reference_d800e1040b7a9dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E87F6707ACD0521C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e87f6707acd0521c(regime);
                    bencher.iter(|| rust_e87f6707acd0521c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E87F6707ACD0521C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e87f6707acd0521c(regime);
                    bencher.iter(|| reference_e87f6707acd0521c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEECE0C2A4D4566D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_feece0c2a4d4566d(regime);
                    bencher.iter(|| rust_feece0c2a4d4566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEECE0C2A4D4566D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_feece0c2a4d4566d(regime);
                    bencher.iter(|| reference_feece0c2a4d4566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_339A8D1D4852B6CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_339a8d1d4852b6ca(regime);
                    bencher.iter(|| rust_339a8d1d4852b6ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_339A8D1D4852B6CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_339a8d1d4852b6ca(regime);
                    bencher.iter(|| reference_339a8d1d4852b6ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54E9CE6F4652C781.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54e9ce6f4652c781(regime);
                    bencher.iter(|| rust_54e9ce6f4652c781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54E9CE6F4652C781.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54e9ce6f4652c781(regime);
                    bencher.iter(|| reference_54e9ce6f4652c781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_721D783FA0B5FE3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_721d783fa0b5fe3f(regime);
                    bencher.iter(|| rust_721d783fa0b5fe3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_721D783FA0B5FE3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_721d783fa0b5fe3f(regime);
                    bencher.iter(|| reference_721d783fa0b5fe3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82DA263129E0E3B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82da263129e0e3b3(regime);
                    bencher.iter(|| rust_82da263129e0e3b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82DA263129E0E3B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82da263129e0e3b3(regime);
                    bencher.iter(|| reference_82da263129e0e3b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3CF1BE712B133FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3cf1be712b133fb(regime);
                    bencher.iter(|| rust_c3cf1be712b133fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3CF1BE712B133FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3cf1be712b133fb(regime);
                    bencher.iter(|| reference_c3cf1be712b133fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5C4A44B19CE180E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5c4a44b19ce180e(regime);
                    bencher.iter(|| rust_c5c4a44b19ce180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5C4A44B19CE180E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5c4a44b19ce180e(regime);
                    bencher.iter(|| reference_c5c4a44b19ce180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA06589E905D8402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea06589e905d8402(regime);
                    bencher.iter(|| rust_ea06589e905d8402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA06589E905D8402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea06589e905d8402(regime);
                    bencher.iter(|| reference_ea06589e905d8402(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F634C6785E918D8E , REFERENCE_F634C6785E918D8E , RUST_F8A4EA63018881F8 , REFERENCE_F8A4EA63018881F8 , RUST_FD4841D80FB0EB00 , REFERENCE_FD4841D80FB0EB00 , RUST_C58A3C56BC6B946C , REFERENCE_C58A3C56BC6B946C , RUST_1286A961FC51155A , REFERENCE_1286A961FC51155A , RUST_7C67799A8D48CDF7 , REFERENCE_7C67799A8D48CDF7 , RUST_D09B7074BCAC76C9 , REFERENCE_D09B7074BCAC76C9 , RUST_D800E1040B7A9DD0 , REFERENCE_D800E1040B7A9DD0 , RUST_E87F6707ACD0521C , REFERENCE_E87F6707ACD0521C , RUST_FEECE0C2A4D4566D , REFERENCE_FEECE0C2A4D4566D , RUST_339A8D1D4852B6CA , REFERENCE_339A8D1D4852B6CA , RUST_54E9CE6F4652C781 , REFERENCE_54E9CE6F4652C781 , RUST_721D783FA0B5FE3F , REFERENCE_721D783FA0B5FE3F , RUST_82DA263129E0E3B3 , REFERENCE_82DA263129E0E3B3 , RUST_C3CF1BE712B133FB , REFERENCE_C3CF1BE712B133FB , RUST_C5C4A44B19CE180E , REFERENCE_C5C4A44B19CE180E , RUST_EA06589E905D8402 , REFERENCE_EA06589E905D8402] , } , } ,);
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
