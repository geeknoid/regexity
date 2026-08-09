//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_000";
regexity::regex!(Native0, "^([iuf])([0-9]+)$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([iuf])([0-9]+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([0-9]+):([0-9]+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([0-9]+):([0-9]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([a-zA-Z-]+)\\(", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([a-zA-Z-]+)\\(", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([A-Z0-9]{3})([A-Z0-9]{2})([A-Z0-9]{2})([A-Z0-9]*)$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^([A-Z0-9]{3})([A-Z0-9]{2})([A-Z0-9]{2})([A-Z0-9]*)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([0-9a-f]{40})$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([0-9a-f]{40})$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^([0-9a-f]{4}):([0-9a-f]{2}):([0-9a-f]{2})\\.([0-9a-f]{1})$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^([0-9a-f]{4}):([0-9a-f]{2}):([0-9a-f]{2})\\.([0-9a-f]{1})$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(?<indention>[[:blank:]]*)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(?<indention>[[:blank:]]*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(#*)", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(#*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z][a-zA-Z0-9-_-]+$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z][a-zA-Z0-9-_-]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z][A-Za-z0-9+.-]+$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z][A-Za-z0-9+.-]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[A-Z][A-Z0-9_]+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[A-Z][A-Z0-9_]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\A[a-z0-9][a-z0-9+-.]+\\z", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\A[a-z0-9][a-z0-9+-.]+\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-z][a-z0-9-]+$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-z][a-z0-9-]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[A-Za-z0-9][A-Za-z0-9-]+[A-Za-z0-9]$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[A-Za-z0-9][A-Za-z0-9-]+[A-Za-z0-9]$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z0-9][a-z0-9._-]{2,63}$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z0-9][a-z0-9._-]{2,63}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-zA-Z0-9][a-zA-Z0-9-_.]{2,62}$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-zA-Z0-9][a-zA-Z0-9-_.]{2,62}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z][-a-zA-Z0-9]{2,149}$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z][-a-zA-Z0-9]{2,149}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[A-Za-z0-9][A-Za-z0-9._:-]{7,127}$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[A-Za-z0-9][A-Za-z0-9._:-]{7,127}$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-z0-9][a-z0-9.-]{1,61}[a-z0-9]$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-z0-9][a-z0-9.-]{1,61}[a-z0-9]$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-zA-Z0-9][a-zA-Z0-9 ._-]*$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z0-9][a-zA-Z0-9 ._-]*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[A-Za-z][A-Za-z0-9_-]*$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[A-Za-z][A-Za-z0-9_-]*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-z0-9][-.a-z0-9]*$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-z0-9][-.a-z0-9]*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-z0-9][a-z0-9._-]*$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-z0-9][a-z0-9._-]*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[A-Za-z_][A-Za-z0-9_-]*$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[A-Za-z_][A-Za-z0-9_-]*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[a-z0-9][a-z0-9-]*$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[a-z0-9][a-z0-9-]*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[A-Za-z0-9][A-Za-z0-9._-]*$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[A-Za-z0-9][A-Za-z0-9._-]*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[a-zA-Z][a-zA-Z0-9_.\\-]*$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[a-zA-Z][a-zA-Z0-9_.\\-]*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[a_][a0_$]*$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[a_][a0_$]*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[_a-zA-Z][_a-zA-Z0-9]*$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[_a-zA-Z][_a-zA-Z0-9]*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[A-Za-z_][A-Za-z0-9_]*$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[A-Za-z_][A-Za-z0-9_]*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[a-zA-Z_:][a-zA-Z0-9_:]*$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[a-zA-Z_:][a-zA-Z0-9_:]*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15710usize,
        id: "9e59a8a043f13d7a",
        pattern: "^([iuf])([0-9]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/xed.go#L996",
        dialect: "go",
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
        index: 16353usize,
        id: "fe3472677198b4e1",
        pattern: "^([0-9]+):([0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tyrl76/golang/blob/5847cbd9af41c99a36ee91191922ff3a65b697a6/pkg/mod/golang.org/x/tools@v0.0.0-20191109212701-97ad0ed33101/godoc/format.go#L285",
        dialect: "go",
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
        index: 9833usize,
        id: "b3bb27df9702d896",
        pattern: "^([a-zA-Z-]+)\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/tocss/sass/helpers.go",
        dialect: "go",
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
        index: 16236usize,
        id: "fcd5dff393bd53b2",
        pattern: "^([A-Z0-9]{3})([A-Z0-9]{2})([A-Z0-9]{2})([A-Z0-9]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/adamf/jetway/blob/133df0ddb25142462832331f70cf9020e40ec59d/pkg/typeb/typeb.go#L112",
        dialect: "go",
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
        index: 9687usize,
        id: "8f6e51515ec70df0",
        pattern: "^([0-9a-f]{40})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/internal/build/env.go",
        dialect: "go",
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
        index: 9688usize,
        id: "97c990b6a0ceddb2",
        pattern: "^([0-9a-f]{4}):([0-9a-f]{2}):([0-9a-f]{2})\\.([0-9a-f]{1})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/dynamic-resource-allocation/deviceattribute/pci_linux.go",
        dialect: "go",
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
        index: 16664usize,
        id: "dc534fe20f8d4f26",
        pattern: "^([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})-([0-9a-fA-F]{16})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nadiapetrovaramaswamy0001-backuparchive/tidb-backup/blob/943584af86310b53ae299585fe958c8a6072088d/br/pkg/stream/backupmetas/parser.go#L43",
        dialect: "go",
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
        index: 9350usize,
        id: "5adf2cbae4828355",
        pattern: "^(?<indention>[[:blank:]]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/prune-junit-xml/logparse/logparse.go",
        dialect: "go",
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
        index: 16633usize,
        id: "f7d3f56c0ad236ed",
        pattern: "^(#*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/ingestion/component/chunker/qa.go#L231",
        dialect: "go",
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
        index: 11569usize,
        id: "16b79d2fb70e372d",
        pattern: "^[a-zA-Z][a-zA-Z0-9-_-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/config/config.go",
        dialect: "go",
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
        index: 11204usize,
        id: "1e1c79427771b49c",
        pattern: "^[A-Za-z][A-Za-z0-9+.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/confmap/confmaptest/configtest.go",
        dialect: "go",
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
        index: 16175usize,
        id: "1f24d87ac320fbc3",
        pattern: "^[A-Z][A-Z0-9_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/RaoulBer/tenant-operator/blob/1680d64f4bb86239a794edad5ddd8e21e9e24c7d/verification/contracts/config_registry_contract_test.go#L148",
        dialect: "go",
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
        index: 7142usize,
        id: "f4690fb6fbd47cdd",
        pattern: "\\A[a-z0-9][a-z0-9+-.]+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/debian/metadata.go",
        dialect: "go",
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
        index: 11640usize,
        id: "f7b7512b25b1d6b5",
        pattern: "^[a-z][a-z0-9-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/config/config.go",
        dialect: "go",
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
        index: 16546usize,
        id: "db58d55b65755935",
        pattern: "^[A-Za-z0-9][A-Za-z0-9-]+[A-Za-z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/digitaltwins/validate/digital_twins_instance_name.go#L15",
        dialect: "go",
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
        index: 16674usize,
        id: "0b782c46a9ee9438",
        pattern: "^[a-z0-9][a-z0-9._-]{2,63}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ShiningWank0/Omni_Money/blob/c9be2cd0284cfaed4ced8d53c0b3b5e8841b889e/backend/atrest/contract.go#L30",
        dialect: "go",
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
        index: 15771usize,
        id: "438777b5847f9dbb",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9-_.]{2,62}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/devcenter/validate/dev_center_project_pool_name.go#L13",
        dialect: "go",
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
        index: 16444usize,
        id: "698ce2b10d31d608",
        pattern: "^[a-zA-Z][-a-zA-Z0-9]{2,149}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/dataprotection/data_protection_backup_policy_data_lake_storage_resource.go#L76",
        dialect: "go",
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
        index: 16673usize,
        id: "870478613a19c9b0",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._:-]{7,127}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ShiningWank0/Omni_Money/blob/c9be2cd0284cfaed4ced8d53c0b3b5e8841b889e/backend/atrest/contract.go#L29",
        dialect: "go",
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
        index: 16328usize,
        id: "03cc41f83afea830",
        pattern: "^[a-z0-9][a-z0-9.-]{1,61}[a-z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/IamYGT/heyserver/blob/53df8ba1089a78ed16d7dd4b68b77431690f61bb/internal/services/snapshot/s3.go#L17",
        dialect: "go",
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
        index: 15884usize,
        id: "168912fb9d24e549",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9 ._-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/the-Drunken-coder/Atlas-Modernization/blob/d9a6e6cf005c21500d8a58088096ae6e768430ca/services/core/internal/actions/validation.go#L26",
        dialect: "go",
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
        index: 15925usize,
        id: "28fc4beb99420ead",
        pattern: "^[A-Za-z][A-Za-z0-9_-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vtmocanu/uzi/blob/303ff68dfd708a66a5416d6400da6542b9410b51/api/internal/agentsource/parser.go#L139",
        dialect: "go",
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
        index: 11465usize,
        id: "2dc820e9404703da",
        pattern: "^[a-z0-9][-.a-z0-9]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/repo/topic.go",
        dialect: "go",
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
        index: 15786usize,
        id: "37f3d6aadc78055d",
        pattern: "^[a-z0-9][a-z0-9._-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DingTalk-Real-AI/dingtalk-workspace-cli/blob/838fde72fcc2f7ac9f5258f5fd42eae8b998571d/scripts/policy/multi-doc-skill-chain/main.go#L33",
        dialect: "go",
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
        index: 16055usize,
        id: "3e9e1b9070e6b334",
        pattern: "^[A-Za-z_][A-Za-z0-9_-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/getjoinery/joinery-agent/blob/0ffb98f4ef9c9de4aa784e4bfde70aa4466a3115/primitives/destructive_restore_database.go#L85",
        dialect: "go",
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
        index: 16330usize,
        id: "501c736c54f19c06",
        pattern: "^[a-z0-9][a-z0-9-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/polymetrics-ai/cli/blob/813f457a925f7ee3fe3bea101a43e445992c8552/internal/connectors/engine/bundle.go#L28",
        dialect: "go",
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
        index: 11181usize,
        id: "535a10bd6e2fd6cd",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/validation/helpers.go",
        dialect: "go",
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
        index: 15702usize,
        id: "5a3bc18d731cd023",
        pattern: "^[a-zA-Z][a-zA-Z0-9_.\\-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/istio/istio/blob/7b68159f4df1a17fd80a1331fe64be7153bf50b8/pkg/util/net/ip.go#L104",
        dialect: "go",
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
        index: 11665usize,
        id: "647c85985ae3c0b5",
        pattern: "^[a_][a0_$]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/event/target/postgresql.go",
        dialect: "go",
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
        index: 11418usize,
        id: "6738ceb8419ab72b",
        pattern: "^[_a-zA-Z][_a-zA-Z0-9]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/admissionregistration/validation/validation.go",
        dialect: "go",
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
        index: 11213usize,
        id: "700098fb6b75bf05",
        pattern: "^[A-Za-z_][A-Za-z0-9_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/chasm/registry.go",
        dialect: "go",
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
        index: 16682usize,
        id: "7b1916c74e1367b3",
        pattern: "^[a-zA-Z_:][a-zA-Z0-9_:]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prismatic-koi/nixos-config/blob/e9394d5eda481cf96e90b620e7b30b0dfdf4b4a5/modules/programs/prism/prism/internal/metrics/metricstest/parse.go#L32",
        dialect: "go",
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
    fn setup_rust_9e59a8a043f13d7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E59A8A043F13D7A,
        GROUP_NAME,
        "count_rust_iuf_0_9_9e59a8a043f13d7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e59a8a043f13d7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e59a8a043f13d7a)]
    fn rust_9e59a8a043f13d7a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e59a8a043f13d7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e59a8a043f13d7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E59A8A043F13D7A,
        GROUP_NAME,
        "count_rust_iuf_0_9_9e59a8a043f13d7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e59a8a043f13d7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e59a8a043f13d7a)]
    fn reference_9e59a8a043f13d7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e59a8a043f13d7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe3472677198b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE3472677198B4E1,
        GROUP_NAME,
        "count_rust_0_9_0_9_fe3472677198b4e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe3472677198b4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe3472677198b4e1)]
    fn rust_fe3472677198b4e1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe3472677198b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe3472677198b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE3472677198B4E1,
        GROUP_NAME,
        "count_rust_0_9_0_9_fe3472677198b4e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe3472677198b4e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe3472677198b4e1)]
    fn reference_fe3472677198b4e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe3472677198b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3bb27df9702d896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3BB27DF9702D896,
        GROUP_NAME,
        "count_rust_a_za_z_b3bb27df9702d896"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3bb27df9702d896)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3bb27df9702d896)]
    fn rust_b3bb27df9702d896(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3bb27df9702d896"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3bb27df9702d896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3BB27DF9702D896,
        GROUP_NAME,
        "count_rust_a_za_z_b3bb27df9702d896"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3bb27df9702d896)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3bb27df9702d896)]
    fn reference_b3bb27df9702d896(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3bb27df9702d896"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcd5dff393bd53b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCD5DFF393BD53B2,
        GROUP_NAME,
        "count_rust_a_z0_9_3_fcd5dff393bd53b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcd5dff393bd53b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcd5dff393bd53b2)]
    fn rust_fcd5dff393bd53b2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcd5dff393bd53b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcd5dff393bd53b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCD5DFF393BD53B2,
        GROUP_NAME,
        "count_rust_a_z0_9_3_fcd5dff393bd53b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcd5dff393bd53b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcd5dff393bd53b2)]
    fn reference_fcd5dff393bd53b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcd5dff393bd53b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f6e51515ec70df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F6E51515EC70DF0,
        GROUP_NAME,
        "count_rust_0_9a_f_40_8f6e51515ec70df0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f6e51515ec70df0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f6e51515ec70df0)]
    fn rust_8f6e51515ec70df0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f6e51515ec70df0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f6e51515ec70df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F6E51515EC70DF0,
        GROUP_NAME,
        "count_rust_0_9a_f_40_8f6e51515ec70df0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f6e51515ec70df0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f6e51515ec70df0)]
    fn reference_8f6e51515ec70df0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f6e51515ec70df0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97c990b6a0ceddb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97C990B6A0CEDDB2,
        GROUP_NAME,
        "count_rust_0_9a_f_4_97c990b6a0ceddb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97c990b6a0ceddb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97c990b6a0ceddb2)]
    fn rust_97c990b6a0ceddb2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97c990b6a0ceddb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97c990b6a0ceddb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97C990B6A0CEDDB2,
        GROUP_NAME,
        "count_rust_0_9a_f_4_97c990b6a0ceddb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97c990b6a0ceddb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97c990b6a0ceddb2)]
    fn reference_97c990b6a0ceddb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97c990b6a0ceddb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc534fe20f8d4f26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC534FE20F8D4F26,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_dc534fe20f8d4f26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc534fe20f8d4f26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc534fe20f8d4f26)]
    fn rust_dc534fe20f8d4f26(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc534fe20f8d4f26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc534fe20f8d4f26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC534FE20F8D4F26,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_dc534fe20f8d4f26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc534fe20f8d4f26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc534fe20f8d4f26)]
    fn reference_dc534fe20f8d4f26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc534fe20f8d4f26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5adf2cbae4828355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ADF2CBAE4828355,
        GROUP_NAME,
        "count_rust_indention_blank_5adf2cbae4828355"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5adf2cbae4828355)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5adf2cbae4828355)]
    fn rust_5adf2cbae4828355(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5adf2cbae4828355"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5adf2cbae4828355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ADF2CBAE4828355,
        GROUP_NAME,
        "count_rust_indention_blank_5adf2cbae4828355"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5adf2cbae4828355)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5adf2cbae4828355)]
    fn reference_5adf2cbae4828355(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5adf2cbae4828355"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7d3f56c0ad236ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7D3F56C0AD236ED,
        GROUP_NAME,
        "count_rust_pattern_f7d3f56c0ad236ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7d3f56c0ad236ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7d3f56c0ad236ed)]
    fn rust_f7d3f56c0ad236ed(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7d3f56c0ad236ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7d3f56c0ad236ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7D3F56C0AD236ED,
        GROUP_NAME,
        "count_rust_pattern_f7d3f56c0ad236ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7d3f56c0ad236ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7d3f56c0ad236ed)]
    fn reference_f7d3f56c0ad236ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7d3f56c0ad236ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16b79d2fb70e372d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16B79D2FB70E372D,
        GROUP_NAME,
        "count_rust_a_za_z_a_16b79d2fb70e372d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16b79d2fb70e372d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16b79d2fb70e372d)]
    fn rust_16b79d2fb70e372d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16b79d2fb70e372d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16b79d2fb70e372d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16B79D2FB70E372D,
        GROUP_NAME,
        "count_rust_a_za_z_a_16b79d2fb70e372d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16b79d2fb70e372d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16b79d2fb70e372d)]
    fn reference_16b79d2fb70e372d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16b79d2fb70e372d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1c79427771b49c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E1C79427771B49C,
        GROUP_NAME,
        "count_rust_a_za_z_a_1e1c79427771b49c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1c79427771b49c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1c79427771b49c)]
    fn rust_1e1c79427771b49c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1c79427771b49c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1c79427771b49c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1C79427771B49C,
        GROUP_NAME,
        "count_rust_a_za_z_a_1e1c79427771b49c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1c79427771b49c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1c79427771b49c)]
    fn reference_1e1c79427771b49c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1c79427771b49c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f24d87ac320fbc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F24D87AC320FBC3,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1f24d87ac320fbc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f24d87ac320fbc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f24d87ac320fbc3)]
    fn rust_1f24d87ac320fbc3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f24d87ac320fbc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f24d87ac320fbc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F24D87AC320FBC3,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1f24d87ac320fbc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f24d87ac320fbc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f24d87ac320fbc3)]
    fn reference_1f24d87ac320fbc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f24d87ac320fbc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4690fb6fbd47cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4690FB6FBD47CDD,
        GROUP_NAME,
        "count_rust_a_a_z0_9_f4690fb6fbd47cdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4690fb6fbd47cdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4690fb6fbd47cdd)]
    fn rust_f4690fb6fbd47cdd(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4690fb6fbd47cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4690fb6fbd47cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4690FB6FBD47CDD,
        GROUP_NAME,
        "count_rust_a_a_z0_9_f4690fb6fbd47cdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4690fb6fbd47cdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4690fb6fbd47cdd)]
    fn reference_f4690fb6fbd47cdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4690fb6fbd47cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b7512b25b1d6b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B7512B25B1D6B5,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f7b7512b25b1d6b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b7512b25b1d6b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b7512b25b1d6b5)]
    fn rust_f7b7512b25b1d6b5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b7512b25b1d6b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b7512b25b1d6b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B7512B25B1D6B5,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f7b7512b25b1d6b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b7512b25b1d6b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b7512b25b1d6b5)]
    fn reference_f7b7512b25b1d6b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b7512b25b1d6b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db58d55b65755935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB58D55B65755935,
        GROUP_NAME,
        "count_rust_a_za_z0_9_db58d55b65755935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db58d55b65755935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db58d55b65755935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db58d55b65755935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db58d55b65755935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db58d55b65755935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db58d55b65755935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db58d55b65755935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db58d55b65755935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db58d55b65755935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db58d55b65755935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db58d55b65755935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db58d55b65755935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db58d55b65755935)]
    fn rust_db58d55b65755935(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db58d55b65755935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db58d55b65755935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB58D55B65755935,
        GROUP_NAME,
        "count_rust_a_za_z0_9_db58d55b65755935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db58d55b65755935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db58d55b65755935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db58d55b65755935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db58d55b65755935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db58d55b65755935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db58d55b65755935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db58d55b65755935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db58d55b65755935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db58d55b65755935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db58d55b65755935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db58d55b65755935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db58d55b65755935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db58d55b65755935)]
    fn reference_db58d55b65755935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db58d55b65755935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b782c46a9ee9438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B782C46A9EE9438,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0b782c46a9ee9438"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b782c46a9ee9438)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b782c46a9ee9438)]
    fn rust_0b782c46a9ee9438(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b782c46a9ee9438"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b782c46a9ee9438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B782C46A9EE9438,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0b782c46a9ee9438"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b782c46a9ee9438)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b782c46a9ee9438)]
    fn reference_0b782c46a9ee9438(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b782c46a9ee9438"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_438777b5847f9dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_438777B5847F9DBB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_438777b5847f9dbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_438777b5847f9dbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_438777b5847f9dbb)]
    fn rust_438777b5847f9dbb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_438777b5847f9dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_438777b5847f9dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_438777B5847F9DBB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_438777b5847f9dbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_438777b5847f9dbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_438777b5847f9dbb)]
    fn reference_438777b5847f9dbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_438777b5847f9dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698ce2b10d31d608(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698CE2B10D31D608,
        GROUP_NAME,
        "count_rust_a_za_z_a_698ce2b10d31d608"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698ce2b10d31d608)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698ce2b10d31d608)]
    fn rust_698ce2b10d31d608(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698ce2b10d31d608"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698ce2b10d31d608(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698CE2B10D31D608,
        GROUP_NAME,
        "count_rust_a_za_z_a_698ce2b10d31d608"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698ce2b10d31d608)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698ce2b10d31d608)]
    fn reference_698ce2b10d31d608(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698ce2b10d31d608"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_870478613a19c9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_870478613A19C9B0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_870478613a19c9b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_870478613a19c9b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_870478613a19c9b0)]
    fn rust_870478613a19c9b0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_870478613a19c9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_870478613a19c9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_870478613A19C9B0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_870478613a19c9b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_870478613a19c9b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_870478613a19c9b0)]
    fn reference_870478613a19c9b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_870478613a19c9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03cc41f83afea830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03CC41F83AFEA830,
        GROUP_NAME,
        "count_rust_a_z0_9_a_03cc41f83afea830"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03cc41f83afea830)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03cc41f83afea830)]
    fn rust_03cc41f83afea830(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03cc41f83afea830"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03cc41f83afea830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03CC41F83AFEA830,
        GROUP_NAME,
        "count_rust_a_z0_9_a_03cc41f83afea830"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03cc41f83afea830)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03cc41f83afea830)]
    fn reference_03cc41f83afea830(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03cc41f83afea830"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_168912fb9d24e549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_168912FB9D24E549,
        GROUP_NAME,
        "count_rust_a_za_z0_9_168912fb9d24e549"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::space_run(args = (8usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::alternating(args = (10usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_168912fb9d24e549)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_168912fb9d24e549)]
    fn rust_168912fb9d24e549(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_168912fb9d24e549"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_168912fb9d24e549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_168912FB9D24E549,
        GROUP_NAME,
        "count_rust_a_za_z0_9_168912fb9d24e549"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_168912fb9d24e549)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_168912fb9d24e549)]
    fn reference_168912fb9d24e549(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_168912fb9d24e549"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28fc4beb99420ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28FC4BEB99420EAD,
        GROUP_NAME,
        "count_rust_a_za_z_a_28fc4beb99420ead"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28fc4beb99420ead)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28fc4beb99420ead)]
    fn rust_28fc4beb99420ead(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28fc4beb99420ead"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28fc4beb99420ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28FC4BEB99420EAD,
        GROUP_NAME,
        "count_rust_a_za_z_a_28fc4beb99420ead"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28fc4beb99420ead)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28fc4beb99420ead)]
    fn reference_28fc4beb99420ead(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28fc4beb99420ead"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dc820e9404703da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DC820E9404703DA,
        GROUP_NAME,
        "count_rust_a_z0_9_a_2dc820e9404703da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dc820e9404703da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dc820e9404703da)]
    fn rust_2dc820e9404703da(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dc820e9404703da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dc820e9404703da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DC820E9404703DA,
        GROUP_NAME,
        "count_rust_a_z0_9_a_2dc820e9404703da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dc820e9404703da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dc820e9404703da)]
    fn reference_2dc820e9404703da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dc820e9404703da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37f3d6aadc78055d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37F3D6AADC78055D,
        GROUP_NAME,
        "count_rust_a_z0_9_a_37f3d6aadc78055d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37f3d6aadc78055d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37f3d6aadc78055d)]
    fn rust_37f3d6aadc78055d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37f3d6aadc78055d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37f3d6aadc78055d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37F3D6AADC78055D,
        GROUP_NAME,
        "count_rust_a_z0_9_a_37f3d6aadc78055d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37f3d6aadc78055d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37f3d6aadc78055d)]
    fn reference_37f3d6aadc78055d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37f3d6aadc78055d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e9e1b9070e6b334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E9E1B9070E6B334,
        GROUP_NAME,
        "count_rust_a_za_z_a_3e9e1b9070e6b334"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e9e1b9070e6b334)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e9e1b9070e6b334)]
    fn rust_3e9e1b9070e6b334(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e9e1b9070e6b334"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e9e1b9070e6b334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E9E1B9070E6B334,
        GROUP_NAME,
        "count_rust_a_za_z_a_3e9e1b9070e6b334"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e9e1b9070e6b334)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e9e1b9070e6b334)]
    fn reference_3e9e1b9070e6b334(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e9e1b9070e6b334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_501c736c54f19c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_501C736C54F19C06,
        GROUP_NAME,
        "count_rust_a_z0_9_a_501c736c54f19c06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_501c736c54f19c06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_501c736c54f19c06)]
    fn rust_501c736c54f19c06(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_501c736c54f19c06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_501c736c54f19c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_501C736C54F19C06,
        GROUP_NAME,
        "count_rust_a_z0_9_a_501c736c54f19c06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_501c736c54f19c06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_501c736c54f19c06)]
    fn reference_501c736c54f19c06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_501c736c54f19c06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_535a10bd6e2fd6cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_535A10BD6E2FD6CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_535a10bd6e2fd6cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_535a10bd6e2fd6cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_535a10bd6e2fd6cd)]
    fn rust_535a10bd6e2fd6cd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_535a10bd6e2fd6cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_535a10bd6e2fd6cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_535A10BD6E2FD6CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_535a10bd6e2fd6cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_535a10bd6e2fd6cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_535a10bd6e2fd6cd)]
    fn reference_535a10bd6e2fd6cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_535a10bd6e2fd6cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a3bc18d731cd023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A3BC18D731CD023,
        GROUP_NAME,
        "count_rust_a_za_z_a_5a3bc18d731cd023"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a3bc18d731cd023)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a3bc18d731cd023)]
    fn rust_5a3bc18d731cd023(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a3bc18d731cd023"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a3bc18d731cd023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A3BC18D731CD023,
        GROUP_NAME,
        "count_rust_a_za_z_a_5a3bc18d731cd023"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a3bc18d731cd023)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a3bc18d731cd023)]
    fn reference_5a3bc18d731cd023(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a3bc18d731cd023"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_647c85985ae3c0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_647C85985AE3C0B5, GROUP_NAME, "count_rust_a_a0_647c85985ae3c0b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_647c85985ae3c0b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_647c85985ae3c0b5)]
    fn rust_647c85985ae3c0b5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_647c85985ae3c0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_647c85985ae3c0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_647C85985AE3C0B5,
        GROUP_NAME,
        "count_rust_a_a0_647c85985ae3c0b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_647c85985ae3c0b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_647c85985ae3c0b5)]
    fn reference_647c85985ae3c0b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_647c85985ae3c0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6738ceb8419ab72b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6738CEB8419AB72B,
        GROUP_NAME,
        "count_rust_a_za_z_a_6738ceb8419ab72b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6738ceb8419ab72b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6738ceb8419ab72b)]
    fn rust_6738ceb8419ab72b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6738ceb8419ab72b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6738ceb8419ab72b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6738CEB8419AB72B,
        GROUP_NAME,
        "count_rust_a_za_z_a_6738ceb8419ab72b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6738ceb8419ab72b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6738ceb8419ab72b)]
    fn reference_6738ceb8419ab72b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6738ceb8419ab72b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_700098fb6b75bf05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_700098FB6B75BF05,
        GROUP_NAME,
        "count_rust_a_za_z_a_700098fb6b75bf05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_700098fb6b75bf05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_700098fb6b75bf05)]
    fn rust_700098fb6b75bf05(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_700098fb6b75bf05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_700098fb6b75bf05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_700098FB6B75BF05,
        GROUP_NAME,
        "count_rust_a_za_z_a_700098fb6b75bf05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_700098fb6b75bf05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_700098fb6b75bf05)]
    fn reference_700098fb6b75bf05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_700098fb6b75bf05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b1916c74e1367b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B1916C74E1367B3,
        GROUP_NAME,
        "count_rust_a_za_z_a_7b1916c74e1367b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b1916c74e1367b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b1916c74e1367b3)]
    fn rust_7b1916c74e1367b3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b1916c74e1367b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b1916c74e1367b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B1916C74E1367B3,
        GROUP_NAME,
        "count_rust_a_za_z_a_7b1916c74e1367b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b1916c74e1367b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b1916c74e1367b3)]
    fn reference_7b1916c74e1367b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b1916c74e1367b3"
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
                criterion::BenchmarkId::new(RUST_9E59A8A043F13D7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e59a8a043f13d7a(regime);
                    bencher.iter(|| rust_9e59a8a043f13d7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E59A8A043F13D7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e59a8a043f13d7a(regime);
                    bencher.iter(|| reference_9e59a8a043f13d7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE3472677198B4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe3472677198b4e1(regime);
                    bencher.iter(|| rust_fe3472677198b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE3472677198B4E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe3472677198b4e1(regime);
                    bencher.iter(|| reference_fe3472677198b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3BB27DF9702D896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3bb27df9702d896(regime);
                    bencher.iter(|| rust_b3bb27df9702d896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3BB27DF9702D896.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3bb27df9702d896(regime);
                    bencher.iter(|| reference_b3bb27df9702d896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCD5DFF393BD53B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcd5dff393bd53b2(regime);
                    bencher.iter(|| rust_fcd5dff393bd53b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCD5DFF393BD53B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcd5dff393bd53b2(regime);
                    bencher.iter(|| reference_fcd5dff393bd53b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F6E51515EC70DF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f6e51515ec70df0(regime);
                    bencher.iter(|| rust_8f6e51515ec70df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F6E51515EC70DF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f6e51515ec70df0(regime);
                    bencher.iter(|| reference_8f6e51515ec70df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97C990B6A0CEDDB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97c990b6a0ceddb2(regime);
                    bencher.iter(|| rust_97c990b6a0ceddb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97C990B6A0CEDDB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97c990b6a0ceddb2(regime);
                    bencher.iter(|| reference_97c990b6a0ceddb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC534FE20F8D4F26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc534fe20f8d4f26(regime);
                    bencher.iter(|| rust_dc534fe20f8d4f26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC534FE20F8D4F26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc534fe20f8d4f26(regime);
                    bencher.iter(|| reference_dc534fe20f8d4f26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ADF2CBAE4828355.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5adf2cbae4828355(regime);
                    bencher.iter(|| rust_5adf2cbae4828355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ADF2CBAE4828355.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5adf2cbae4828355(regime);
                    bencher.iter(|| reference_5adf2cbae4828355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7D3F56C0AD236ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7d3f56c0ad236ed(regime);
                    bencher.iter(|| rust_f7d3f56c0ad236ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7D3F56C0AD236ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7d3f56c0ad236ed(regime);
                    bencher.iter(|| reference_f7d3f56c0ad236ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16B79D2FB70E372D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16b79d2fb70e372d(regime);
                    bencher.iter(|| rust_16b79d2fb70e372d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16B79D2FB70E372D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16b79d2fb70e372d(regime);
                    bencher.iter(|| reference_16b79d2fb70e372d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1C79427771B49C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1c79427771b49c(regime);
                    bencher.iter(|| rust_1e1c79427771b49c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1C79427771B49C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1c79427771b49c(regime);
                    bencher.iter(|| reference_1e1c79427771b49c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F24D87AC320FBC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f24d87ac320fbc3(regime);
                    bencher.iter(|| rust_1f24d87ac320fbc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F24D87AC320FBC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f24d87ac320fbc3(regime);
                    bencher.iter(|| reference_1f24d87ac320fbc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4690FB6FBD47CDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4690fb6fbd47cdd(regime);
                    bencher.iter(|| rust_f4690fb6fbd47cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4690FB6FBD47CDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4690fb6fbd47cdd(regime);
                    bencher.iter(|| reference_f4690fb6fbd47cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B7512B25B1D6B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b7512b25b1d6b5(regime);
                    bencher.iter(|| rust_f7b7512b25b1d6b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B7512B25B1D6B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b7512b25b1d6b5(regime);
                    bencher.iter(|| reference_f7b7512b25b1d6b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB58D55B65755935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db58d55b65755935(regime);
                    bencher.iter(|| rust_db58d55b65755935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB58D55B65755935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db58d55b65755935(regime);
                    bencher.iter(|| reference_db58d55b65755935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B782C46A9EE9438.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b782c46a9ee9438(regime);
                    bencher.iter(|| rust_0b782c46a9ee9438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B782C46A9EE9438.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b782c46a9ee9438(regime);
                    bencher.iter(|| reference_0b782c46a9ee9438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_438777B5847F9DBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_438777b5847f9dbb(regime);
                    bencher.iter(|| rust_438777b5847f9dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_438777B5847F9DBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_438777b5847f9dbb(regime);
                    bencher.iter(|| reference_438777b5847f9dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698CE2B10D31D608.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698ce2b10d31d608(regime);
                    bencher.iter(|| rust_698ce2b10d31d608(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698CE2B10D31D608.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698ce2b10d31d608(regime);
                    bencher.iter(|| reference_698ce2b10d31d608(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_870478613A19C9B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_870478613a19c9b0(regime);
                    bencher.iter(|| rust_870478613a19c9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_870478613A19C9B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_870478613a19c9b0(regime);
                    bencher.iter(|| reference_870478613a19c9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03CC41F83AFEA830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03cc41f83afea830(regime);
                    bencher.iter(|| rust_03cc41f83afea830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03CC41F83AFEA830.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03cc41f83afea830(regime);
                    bencher.iter(|| reference_03cc41f83afea830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_168912FB9D24E549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_168912fb9d24e549(regime);
                    bencher.iter(|| rust_168912fb9d24e549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_168912FB9D24E549.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_168912fb9d24e549(regime);
                    bencher.iter(|| reference_168912fb9d24e549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28FC4BEB99420EAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28fc4beb99420ead(regime);
                    bencher.iter(|| rust_28fc4beb99420ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28FC4BEB99420EAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28fc4beb99420ead(regime);
                    bencher.iter(|| reference_28fc4beb99420ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DC820E9404703DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dc820e9404703da(regime);
                    bencher.iter(|| rust_2dc820e9404703da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DC820E9404703DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dc820e9404703da(regime);
                    bencher.iter(|| reference_2dc820e9404703da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37F3D6AADC78055D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37f3d6aadc78055d(regime);
                    bencher.iter(|| rust_37f3d6aadc78055d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37F3D6AADC78055D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37f3d6aadc78055d(regime);
                    bencher.iter(|| reference_37f3d6aadc78055d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E9E1B9070E6B334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e9e1b9070e6b334(regime);
                    bencher.iter(|| rust_3e9e1b9070e6b334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E9E1B9070E6B334.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e9e1b9070e6b334(regime);
                    bencher.iter(|| reference_3e9e1b9070e6b334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_501C736C54F19C06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_501c736c54f19c06(regime);
                    bencher.iter(|| rust_501c736c54f19c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_501C736C54F19C06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_501c736c54f19c06(regime);
                    bencher.iter(|| reference_501c736c54f19c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_535A10BD6E2FD6CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_535a10bd6e2fd6cd(regime);
                    bencher.iter(|| rust_535a10bd6e2fd6cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_535A10BD6E2FD6CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_535a10bd6e2fd6cd(regime);
                    bencher.iter(|| reference_535a10bd6e2fd6cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A3BC18D731CD023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a3bc18d731cd023(regime);
                    bencher.iter(|| rust_5a3bc18d731cd023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A3BC18D731CD023.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a3bc18d731cd023(regime);
                    bencher.iter(|| reference_5a3bc18d731cd023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_647C85985AE3C0B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_647c85985ae3c0b5(regime);
                    bencher.iter(|| rust_647c85985ae3c0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_647C85985AE3C0B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_647c85985ae3c0b5(regime);
                    bencher.iter(|| reference_647c85985ae3c0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6738CEB8419AB72B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6738ceb8419ab72b(regime);
                    bencher.iter(|| rust_6738ceb8419ab72b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6738CEB8419AB72B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6738ceb8419ab72b(regime);
                    bencher.iter(|| reference_6738ceb8419ab72b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_700098FB6B75BF05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_700098fb6b75bf05(regime);
                    bencher.iter(|| rust_700098fb6b75bf05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_700098FB6B75BF05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_700098fb6b75bf05(regime);
                    bencher.iter(|| reference_700098fb6b75bf05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B1916C74E1367B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b1916c74e1367b3(regime);
                    bencher.iter(|| rust_7b1916c74e1367b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B1916C74E1367B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b1916c74e1367b3(regime);
                    bencher.iter(|| reference_7b1916c74e1367b3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9E59A8A043F13D7A , REFERENCE_9E59A8A043F13D7A , RUST_FE3472677198B4E1 , REFERENCE_FE3472677198B4E1 , RUST_B3BB27DF9702D896 , REFERENCE_B3BB27DF9702D896 , RUST_FCD5DFF393BD53B2 , REFERENCE_FCD5DFF393BD53B2 , RUST_8F6E51515EC70DF0 , REFERENCE_8F6E51515EC70DF0 , RUST_97C990B6A0CEDDB2 , REFERENCE_97C990B6A0CEDDB2 , RUST_DC534FE20F8D4F26 , REFERENCE_DC534FE20F8D4F26 , RUST_5ADF2CBAE4828355 , REFERENCE_5ADF2CBAE4828355 , RUST_F7D3F56C0AD236ED , REFERENCE_F7D3F56C0AD236ED , RUST_16B79D2FB70E372D , REFERENCE_16B79D2FB70E372D , RUST_1E1C79427771B49C , REFERENCE_1E1C79427771B49C , RUST_1F24D87AC320FBC3 , REFERENCE_1F24D87AC320FBC3 , RUST_F4690FB6FBD47CDD , REFERENCE_F4690FB6FBD47CDD , RUST_F7B7512B25B1D6B5 , REFERENCE_F7B7512B25B1D6B5 , RUST_DB58D55B65755935 , REFERENCE_DB58D55B65755935 , RUST_0B782C46A9EE9438 , REFERENCE_0B782C46A9EE9438 , RUST_438777B5847F9DBB , REFERENCE_438777B5847F9DBB , RUST_698CE2B10D31D608 , REFERENCE_698CE2B10D31D608 , RUST_870478613A19C9B0 , REFERENCE_870478613A19C9B0 , RUST_03CC41F83AFEA830 , REFERENCE_03CC41F83AFEA830 , RUST_168912FB9D24E549 , REFERENCE_168912FB9D24E549 , RUST_28FC4BEB99420EAD , REFERENCE_28FC4BEB99420EAD , RUST_2DC820E9404703DA , REFERENCE_2DC820E9404703DA , RUST_37F3D6AADC78055D , REFERENCE_37F3D6AADC78055D , RUST_3E9E1B9070E6B334 , REFERENCE_3E9E1B9070E6B334 , RUST_501C736C54F19C06 , REFERENCE_501C736C54F19C06 , RUST_535A10BD6E2FD6CD , REFERENCE_535A10BD6E2FD6CD , RUST_5A3BC18D731CD023 , REFERENCE_5A3BC18D731CD023 , RUST_647C85985AE3C0B5 , REFERENCE_647C85985AE3C0B5 , RUST_6738CEB8419AB72B , REFERENCE_6738CEB8419AB72B , RUST_700098FB6B75BF05 , REFERENCE_700098FB6B75BF05 , RUST_7B1916C74E1367B3 , REFERENCE_7B1916C74E1367B3] , } , } ,);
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
