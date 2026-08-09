//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$|[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?(?:_[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?)+)$",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?:[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$|[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?(?:_[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?)+)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[a-zA-Z][a-zA-Z0-9+.-]*://[a-zA-Z0-9.-]+(:[0-9]+)?$",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[a-zA-Z][a-zA-Z0-9+.-]*://[a-zA-Z0-9.-]+(:[0-9]+)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-zA-Z][a-zA-Z0-9+.-]*://\\[[0-9a-fA-F:]+](:[0-9]+)?$",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^[a-zA-Z][a-zA-Z0-9+.-]*://\\[[0-9a-fA-F:]+](:[0-9]+)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-z0-9]([-a-z0-9.]*[a-z0-9])?$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-z0-9]([-a-z0-9.]*[a-z0-9])?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[0-9a-fA-F]{2}(:[0-9a-fA-F]{2})+$",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9a-fA-F]{2}(:[0-9a-fA-F]{2})+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2}))?$",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2}))?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?:[0-9a-zA-Z\\-%._]*://)?\\[?([0-9a-zA-Z\\-%._:]*)]?:([0-9]+)",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?:[0-9a-zA-Z\\-%._]*://)?\\[?([0-9a-zA-Z\\-%._:]*)]?:([0-9]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^urn:[a-z0-9][a-z0-9-]{0,31}:([a-z0-9()+,-.:=@;$_!*']|%[0-9a-f]{2})++$",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^urn:[a-z0-9][a-z0-9-]{0,31}:([a-z0-9()+,-.:=@;$_!*']|%[0-9a-f]{2})++$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?:_[0-9]++)+$", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?:_[0-9]++)+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "python3(\\.[0-9]+)?$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "python3(\\.[0-9]+)?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
static ENTRIES: [support::Entry; 12usize] = [
    support::Entry {
        local: 0usize,
        index: 11645usize,
        id: "4e6f347dbc955351",
        pattern: "^[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleMethodNameCheck.java",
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
        index: 9161usize,
        id: "f6ac9cac3d428763",
        pattern: "^(?:[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?$|[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?(?:_[a-z][a-z0-9]++(?:[A-Z][a-z0-9]++)*+[A-Z]?)+)$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleMethodNameCheck.java",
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
        index: 11567usize,
        id: "9cbfee0bcf17c7ee",
        pattern: "^[a-zA-Z][a-zA-Z0-9+.-]*://[a-zA-Z0-9.-]+(:[0-9]+)?$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/rest/admin-v2/services/src/main/java/org/keycloak/representations/admin/v2/validators/ValidWebOriginValidator.java",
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
        index: 11568usize,
        id: "62a6639ec7aec3c5",
        pattern: "^[a-zA-Z][a-zA-Z0-9+.-]*://\\[[0-9a-fA-F:]+](:[0-9]+)?$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/rest/admin-v2/services/src/main/java/org/keycloak/representations/admin/v2/validators/ValidWebOriginValidator.java",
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
        index: 11461usize,
        id: "0f77a399f3ba3e6e",
        pattern: "^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-filesystems/flink-s3-fs-native/src/main/java/org/apache/flink/fs/s3native/token/NativeS3DelegationTokenProvider.java",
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
        index: 11456usize,
        id: "68266ec2d3aff51e",
        pattern: "^[a-z0-9]([-a-z0-9.]*[a-z0-9])?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-kubernetes/src/main/java/org/apache/flink/kubernetes/kubeclient/decorators/PersistentVolumeClaimMountDecorator.java",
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
        index: 11085usize,
        id: "2ea5cec8505dcfa5",
        pattern: "^[0-9a-fA-F]{2}(:[0-9a-fA-F]{2})+$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/security/PKCS12Attribute.java",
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
        index: 8769usize,
        id: "d09d79b707004981",
        pattern: "^((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2})\\.)?((?:0|[1-9][0-9]{0,2}))?$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/index/mapper/IpPrefixAutomatonUtil.java",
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
        index: 9138usize,
        id: "f1732a7418b42d27",
        pattern: "^(?:[0-9a-zA-Z\\-%._]*://)?\\[?([0-9a-zA-Z\\-%._:]*)]?:([0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/utils/Utils.java",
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
        index: 12895usize,
        id: "b4ff513f7606cb8d",
        pattern: "^urn:[a-z0-9][a-z0-9-]{0,31}:([a-z0-9()+,-.:=@;$_!*']|%[0-9a-f]{2})++$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/protocol/oidc/resourceindicators/ResourceIndicatorValidation.java",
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
        index: 1079usize,
        id: "1663a14ad4ab8721",
        pattern: "(?:_[0-9]++)+$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleMethodNameCheck.java",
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
        index: 13674usize,
        id: "b69420455ccacf61",
        pattern: "python3(\\.[0-9]+)?$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/python/python-sdk/backend/src/com/jetbrains/python/sdk/flavors/UnixPythonSdkFlavor.java",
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
];
mod measurements {
    use super::*;
    fn setup_native_4e6f347dbc955351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E6F347DBC955351,
        GROUP_NAME,
        "count_java_a_z_a_z0_4e6f347dbc955351"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e6f347dbc955351)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e6f347dbc955351)]
    fn native_4e6f347dbc955351(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e6f347dbc955351"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e6f347dbc955351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E6F347DBC955351,
        GROUP_NAME,
        "count_rust_a_z_a_z0_4e6f347dbc955351"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e6f347dbc955351)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e6f347dbc955351)]
    fn rust_4e6f347dbc955351(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e6f347dbc955351"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e6f347dbc955351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E6F347DBC955351,
        GROUP_NAME,
        "count_rust_a_z_a_z0_4e6f347dbc955351"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e6f347dbc955351)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e6f347dbc955351)]
    fn reference_4e6f347dbc955351(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e6f347dbc955351"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6ac9cac3d428763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6AC9CAC3D428763,
        GROUP_NAME,
        "count_java_a_z_a_z0_f6ac9cac3d428763"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6ac9cac3d428763)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6ac9cac3d428763)]
    fn native_f6ac9cac3d428763(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6ac9cac3d428763"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ac9cac3d428763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6AC9CAC3D428763,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f6ac9cac3d428763"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ac9cac3d428763)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ac9cac3d428763)]
    fn rust_f6ac9cac3d428763(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ac9cac3d428763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ac9cac3d428763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6AC9CAC3D428763,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f6ac9cac3d428763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ac9cac3d428763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ac9cac3d428763)]
    fn reference_f6ac9cac3d428763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ac9cac3d428763"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cbfee0bcf17c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CBFEE0BCF17C7EE,
        GROUP_NAME,
        "count_java_a_za_z_a_9cbfee0bcf17c7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cbfee0bcf17c7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cbfee0bcf17c7ee)]
    fn native_9cbfee0bcf17c7ee(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cbfee0bcf17c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cbfee0bcf17c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CBFEE0BCF17C7EE,
        GROUP_NAME,
        "count_rust_a_za_z_a_9cbfee0bcf17c7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cbfee0bcf17c7ee)]
    fn rust_9cbfee0bcf17c7ee(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cbfee0bcf17c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cbfee0bcf17c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CBFEE0BCF17C7EE,
        GROUP_NAME,
        "count_rust_a_za_z_a_9cbfee0bcf17c7ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cbfee0bcf17c7ee)]
    fn reference_9cbfee0bcf17c7ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cbfee0bcf17c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62a6639ec7aec3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62A6639EC7AEC3C5,
        GROUP_NAME,
        "count_java_a_za_z_a_62a6639ec7aec3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62a6639ec7aec3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62a6639ec7aec3c5)]
    fn native_62a6639ec7aec3c5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62a6639ec7aec3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62a6639ec7aec3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62A6639EC7AEC3C5,
        GROUP_NAME,
        "count_rust_a_za_z_a_62a6639ec7aec3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62a6639ec7aec3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62a6639ec7aec3c5)]
    fn rust_62a6639ec7aec3c5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62a6639ec7aec3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62a6639ec7aec3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62A6639EC7AEC3C5,
        GROUP_NAME,
        "count_rust_a_za_z_a_62a6639ec7aec3c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62a6639ec7aec3c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62a6639ec7aec3c5)]
    fn reference_62a6639ec7aec3c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62a6639ec7aec3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f77a399f3ba3e6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F77A399F3BA3E6E,
        GROUP_NAME,
        "count_java_a_z0_9_a_0f77a399f3ba3e6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f77a399f3ba3e6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f77a399f3ba3e6e)]
    fn native_0f77a399f3ba3e6e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f77a399f3ba3e6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f77a399f3ba3e6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F77A399F3BA3E6E,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0f77a399f3ba3e6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f77a399f3ba3e6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f77a399f3ba3e6e)]
    fn rust_0f77a399f3ba3e6e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f77a399f3ba3e6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f77a399f3ba3e6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F77A399F3BA3E6E,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0f77a399f3ba3e6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f77a399f3ba3e6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f77a399f3ba3e6e)]
    fn reference_0f77a399f3ba3e6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f77a399f3ba3e6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68266ec2d3aff51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68266EC2D3AFF51E,
        GROUP_NAME,
        "count_java_a_z0_9_a_68266ec2d3aff51e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::space_run(args = (8usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::alternating(args = (10usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68266ec2d3aff51e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68266ec2d3aff51e)]
    fn native_68266ec2d3aff51e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68266ec2d3aff51e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68266ec2d3aff51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68266EC2D3AFF51E,
        GROUP_NAME,
        "count_rust_a_z0_9_a_68266ec2d3aff51e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68266ec2d3aff51e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68266ec2d3aff51e)]
    fn rust_68266ec2d3aff51e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68266ec2d3aff51e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68266ec2d3aff51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68266EC2D3AFF51E,
        GROUP_NAME,
        "count_rust_a_z0_9_a_68266ec2d3aff51e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68266ec2d3aff51e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68266ec2d3aff51e)]
    fn reference_68266ec2d3aff51e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68266ec2d3aff51e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ea5cec8505dcfa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EA5CEC8505DCFA5,
        GROUP_NAME,
        "count_java_0_9a_fa_f_2ea5cec8505dcfa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ea5cec8505dcfa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ea5cec8505dcfa5)]
    fn native_2ea5cec8505dcfa5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ea5cec8505dcfa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ea5cec8505dcfa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EA5CEC8505DCFA5,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_2ea5cec8505dcfa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ea5cec8505dcfa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ea5cec8505dcfa5)]
    fn rust_2ea5cec8505dcfa5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ea5cec8505dcfa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ea5cec8505dcfa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EA5CEC8505DCFA5,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_2ea5cec8505dcfa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ea5cec8505dcfa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ea5cec8505dcfa5)]
    fn reference_2ea5cec8505dcfa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ea5cec8505dcfa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d09d79b707004981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D09D79B707004981,
        GROUP_NAME,
        "count_java_0_1_9_0_d09d79b707004981"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d09d79b707004981)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d09d79b707004981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d09d79b707004981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d09d79b707004981)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d09d79b707004981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d09d79b707004981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d09d79b707004981)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d09d79b707004981)]
    #[bench::space_run(args = (8usize), setup = setup_native_d09d79b707004981)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d09d79b707004981)]
    #[bench::alternating(args = (10usize), setup = setup_native_d09d79b707004981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d09d79b707004981)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d09d79b707004981)]
    fn native_d09d79b707004981(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d09d79b707004981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d09d79b707004981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D09D79B707004981,
        GROUP_NAME,
        "count_rust_0_1_9_0_d09d79b707004981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d09d79b707004981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d09d79b707004981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d09d79b707004981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d09d79b707004981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d09d79b707004981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d09d79b707004981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d09d79b707004981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d09d79b707004981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d09d79b707004981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d09d79b707004981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d09d79b707004981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d09d79b707004981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d09d79b707004981)]
    fn rust_d09d79b707004981(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d09d79b707004981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d09d79b707004981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D09D79B707004981,
        GROUP_NAME,
        "count_rust_0_1_9_0_d09d79b707004981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d09d79b707004981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d09d79b707004981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d09d79b707004981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d09d79b707004981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d09d79b707004981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d09d79b707004981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d09d79b707004981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d09d79b707004981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d09d79b707004981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d09d79b707004981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d09d79b707004981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d09d79b707004981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d09d79b707004981)]
    fn reference_d09d79b707004981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d09d79b707004981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1732a7418b42d27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1732A7418B42D27,
        GROUP_NAME,
        "count_rust_0_9a_za_z_f1732a7418b42d27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1732a7418b42d27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1732a7418b42d27)]
    fn rust_f1732a7418b42d27(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1732a7418b42d27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1732a7418b42d27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1732A7418B42D27,
        GROUP_NAME,
        "count_rust_0_9a_za_z_f1732a7418b42d27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1732a7418b42d27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1732a7418b42d27)]
    fn reference_f1732a7418b42d27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1732a7418b42d27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4ff513f7606cb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4FF513F7606CB8D,
        GROUP_NAME,
        "count_java_urn_a_z0_9_b4ff513f7606cb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4ff513f7606cb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4ff513f7606cb8d)]
    fn native_b4ff513f7606cb8d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4ff513f7606cb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4ff513f7606cb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4FF513F7606CB8D,
        GROUP_NAME,
        "count_rust_urn_a_z0_9_b4ff513f7606cb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4ff513f7606cb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4ff513f7606cb8d)]
    fn rust_b4ff513f7606cb8d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4ff513f7606cb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4ff513f7606cb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4FF513F7606CB8D,
        GROUP_NAME,
        "count_rust_urn_a_z0_9_b4ff513f7606cb8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4ff513f7606cb8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4ff513f7606cb8d)]
    fn reference_b4ff513f7606cb8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4ff513f7606cb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1663a14ad4ab8721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1663A14AD4AB8721, GROUP_NAME, "count_java_0_9_1663a14ad4ab8721")]
    #[bench::empty(args = (0usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::space_run(args = (8usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::alternating(args = (10usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1663a14ad4ab8721)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1663a14ad4ab8721)]
    fn native_1663a14ad4ab8721(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1663a14ad4ab8721"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1663a14ad4ab8721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1663A14AD4AB8721, GROUP_NAME, "count_rust_0_9_1663a14ad4ab8721")]
    #[bench::empty(args = (0usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1663a14ad4ab8721)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1663a14ad4ab8721)]
    fn rust_1663a14ad4ab8721(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1663a14ad4ab8721"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1663a14ad4ab8721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1663A14AD4AB8721,
        GROUP_NAME,
        "count_rust_0_9_1663a14ad4ab8721"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1663a14ad4ab8721)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1663a14ad4ab8721)]
    fn reference_1663a14ad4ab8721(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1663a14ad4ab8721"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b69420455ccacf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B69420455CCACF61,
        GROUP_NAME,
        "count_java_python3_0_9_b69420455ccacf61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b69420455ccacf61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b69420455ccacf61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b69420455ccacf61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b69420455ccacf61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b69420455ccacf61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b69420455ccacf61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b69420455ccacf61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b69420455ccacf61)]
    #[bench::space_run(args = (8usize), setup = setup_native_b69420455ccacf61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b69420455ccacf61)]
    #[bench::alternating(args = (10usize), setup = setup_native_b69420455ccacf61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b69420455ccacf61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b69420455ccacf61)]
    fn native_b69420455ccacf61(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b69420455ccacf61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b69420455ccacf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B69420455CCACF61,
        GROUP_NAME,
        "count_rust_python3_0_9_b69420455ccacf61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b69420455ccacf61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b69420455ccacf61)]
    fn rust_b69420455ccacf61(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b69420455ccacf61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b69420455ccacf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B69420455CCACF61,
        GROUP_NAME,
        "count_rust_python3_0_9_b69420455ccacf61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b69420455ccacf61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b69420455ccacf61)]
    fn reference_b69420455ccacf61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b69420455ccacf61"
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
                criterion::BenchmarkId::new(NATIVE_4E6F347DBC955351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e6f347dbc955351(regime);
                    bencher.iter(|| native_4e6f347dbc955351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E6F347DBC955351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e6f347dbc955351(regime);
                    bencher.iter(|| rust_4e6f347dbc955351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E6F347DBC955351.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e6f347dbc955351(regime);
                    bencher.iter(|| reference_4e6f347dbc955351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6AC9CAC3D428763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6ac9cac3d428763(regime);
                    bencher.iter(|| native_f6ac9cac3d428763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6AC9CAC3D428763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ac9cac3d428763(regime);
                    bencher.iter(|| rust_f6ac9cac3d428763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6AC9CAC3D428763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ac9cac3d428763(regime);
                    bencher.iter(|| reference_f6ac9cac3d428763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CBFEE0BCF17C7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cbfee0bcf17c7ee(regime);
                    bencher.iter(|| native_9cbfee0bcf17c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CBFEE0BCF17C7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cbfee0bcf17c7ee(regime);
                    bencher.iter(|| rust_9cbfee0bcf17c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CBFEE0BCF17C7EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cbfee0bcf17c7ee(regime);
                    bencher.iter(|| reference_9cbfee0bcf17c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62A6639EC7AEC3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62a6639ec7aec3c5(regime);
                    bencher.iter(|| native_62a6639ec7aec3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62A6639EC7AEC3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62a6639ec7aec3c5(regime);
                    bencher.iter(|| rust_62a6639ec7aec3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62A6639EC7AEC3C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62a6639ec7aec3c5(regime);
                    bencher.iter(|| reference_62a6639ec7aec3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F77A399F3BA3E6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f77a399f3ba3e6e(regime);
                    bencher.iter(|| native_0f77a399f3ba3e6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F77A399F3BA3E6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f77a399f3ba3e6e(regime);
                    bencher.iter(|| rust_0f77a399f3ba3e6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F77A399F3BA3E6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f77a399f3ba3e6e(regime);
                    bencher.iter(|| reference_0f77a399f3ba3e6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68266EC2D3AFF51E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68266ec2d3aff51e(regime);
                    bencher.iter(|| native_68266ec2d3aff51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68266EC2D3AFF51E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68266ec2d3aff51e(regime);
                    bencher.iter(|| rust_68266ec2d3aff51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68266EC2D3AFF51E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68266ec2d3aff51e(regime);
                    bencher.iter(|| reference_68266ec2d3aff51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EA5CEC8505DCFA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ea5cec8505dcfa5(regime);
                    bencher.iter(|| native_2ea5cec8505dcfa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EA5CEC8505DCFA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ea5cec8505dcfa5(regime);
                    bencher.iter(|| rust_2ea5cec8505dcfa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EA5CEC8505DCFA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ea5cec8505dcfa5(regime);
                    bencher.iter(|| reference_2ea5cec8505dcfa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D09D79B707004981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d09d79b707004981(regime);
                    bencher.iter(|| native_d09d79b707004981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D09D79B707004981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d09d79b707004981(regime);
                    bencher.iter(|| rust_d09d79b707004981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D09D79B707004981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d09d79b707004981(regime);
                    bencher.iter(|| reference_d09d79b707004981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1732A7418B42D27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1732a7418b42d27(regime);
                    bencher.iter(|| rust_f1732a7418b42d27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1732A7418B42D27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1732a7418b42d27(regime);
                    bencher.iter(|| reference_f1732a7418b42d27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4FF513F7606CB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4ff513f7606cb8d(regime);
                    bencher.iter(|| native_b4ff513f7606cb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4FF513F7606CB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4ff513f7606cb8d(regime);
                    bencher.iter(|| rust_b4ff513f7606cb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4FF513F7606CB8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4ff513f7606cb8d(regime);
                    bencher.iter(|| reference_b4ff513f7606cb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1663A14AD4AB8721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1663a14ad4ab8721(regime);
                    bencher.iter(|| native_1663a14ad4ab8721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1663A14AD4AB8721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1663a14ad4ab8721(regime);
                    bencher.iter(|| rust_1663a14ad4ab8721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1663A14AD4AB8721.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1663a14ad4ab8721(regime);
                    bencher.iter(|| reference_1663a14ad4ab8721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B69420455CCACF61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b69420455ccacf61(regime);
                    bencher.iter(|| native_b69420455ccacf61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B69420455CCACF61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b69420455ccacf61(regime);
                    bencher.iter(|| rust_b69420455ccacf61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B69420455CCACF61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b69420455ccacf61(regime);
                    bencher.iter(|| reference_b69420455ccacf61(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4E6F347DBC955351 , RUST_4E6F347DBC955351 , REFERENCE_4E6F347DBC955351 , NATIVE_F6AC9CAC3D428763 , RUST_F6AC9CAC3D428763 , REFERENCE_F6AC9CAC3D428763 , NATIVE_9CBFEE0BCF17C7EE , RUST_9CBFEE0BCF17C7EE , REFERENCE_9CBFEE0BCF17C7EE , NATIVE_62A6639EC7AEC3C5 , RUST_62A6639EC7AEC3C5 , REFERENCE_62A6639EC7AEC3C5 , NATIVE_0F77A399F3BA3E6E , RUST_0F77A399F3BA3E6E , REFERENCE_0F77A399F3BA3E6E , NATIVE_68266EC2D3AFF51E , RUST_68266EC2D3AFF51E , REFERENCE_68266EC2D3AFF51E , NATIVE_2EA5CEC8505DCFA5 , RUST_2EA5CEC8505DCFA5 , REFERENCE_2EA5CEC8505DCFA5 , NATIVE_D09D79B707004981 , RUST_D09D79B707004981 , REFERENCE_D09D79B707004981 , RUST_F1732A7418B42D27 , REFERENCE_F1732A7418B42D27 , NATIVE_B4FF513F7606CB8D , RUST_B4FF513F7606CB8D , REFERENCE_B4FF513F7606CB8D , NATIVE_1663A14AD4AB8721 , RUST_1663A14AD4AB8721 , REFERENCE_1663A14AD4AB8721 , NATIVE_B69420455CCACF61 , RUST_B69420455CCACF61 , REFERENCE_B69420455CCACF61] , } , } ,);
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
