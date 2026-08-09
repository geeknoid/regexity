//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_literal_ascii_000";
regexity::regex!(Native0, "(?is)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?is)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "bar", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "bar", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "lines elided \\(caveman\\)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "lines elided \\(caveman\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "requires Dataverse to be", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "requires Dataverse to be", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "VCL-only attributes not supported on Compute services",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "VCL-only attributes not supported on Compute services",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\"EventType\":\"client_", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\"EventType\":\"client_", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "Invalid Import ID", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "Invalid Import ID", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "Invalid Attribute Combination", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "Invalid Attribute Combination", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "test error", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "test error", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Conflicting `gzip_level` and `compression_codec`",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Conflicting `gzip_level` and `compression_codec`",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "@query map", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "@query map", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Error: Insufficient destination_datasource blocks",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Error: Insufficient destination_datasource blocks",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.root\\.io", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.root\\.io", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "new size_in_gib should be greater than the existing one",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "new size_in_gib should be greater than the existing one",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "MATRIX_FAN_OUT_CONCURRENCY", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "MATRIX_FAN_OUT_CONCURRENCY", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "uid must be a non-empty string", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "uid must be a non-empty string", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "__\\$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "__\\$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "lines", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "lines", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Error: Unable to create SLO", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Error: Unable to create SLO", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "An argument named \"unexpected_attr\" is not expected here",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "An argument named \"unexpected_attr\" is not expected here",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "When boot_configuration_database_protection is enabled",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "When boot_configuration_database_protection is enabled",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "quarantine_non_executables_on_write requires detect_non_executables_on_write",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "quarantine_non_executables_on_write requires detect_non_executables_on_write",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\"invalid\"", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\"invalid\"", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "Copyright \\(C\\) YEAR by AUTHOR EMAIL",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "Copyright \\(C\\) YEAR by AUTHOR EMAIL",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "0\\.200 0\\.200 0\\.200 rg", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "0\\.200 0\\.200 0\\.200 rg", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "LaTeX Warning: There were undefined references",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "LaTeX Warning: There were undefined references",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "HLC upper bound delta -100 should be positive",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "HLC upper bound delta -100 should be positive",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "wrong", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "wrong", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Error:", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Error:", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "VALIDATION_ACTION_INSPECT_NOT_ALLOWED",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "VALIDATION_ACTION_INSPECT_NOT_ALLOWED",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16213usize,
        id: "d6b1ca692504317b",
        pattern: "(?is)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L21",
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
        index: 1424usize,
        id: "df885db7db02bfbe",
        pattern: "(?i)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/middlewares/ingressnginx/rewritetarget/rewrite_target.go",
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
        index: 16155usize,
        id: "003934191339461a",
        pattern: "bar",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gotenberg/gotenberg/blob/0b16b0ab34e6016cd8c05ed998bfd56ba422229e/pkg/gotenberg/flags_test.go#L810",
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
        index: 15713usize,
        id: "01495155c73b0dad",
        pattern: "lines elided \\(caveman\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/engine/compressors/terminal.go#L33",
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
        index: 16167usize,
        id: "09501a07b5de258f",
        pattern: "\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/Momento/blob/201c1eaca1c096432638c9de5a36990437562402/internal/httpapi/row_error_guard_test.go#L45",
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
        index: 16070usize,
        id: "14d6705f4ce58cb6",
        pattern: "requires Dataverse to be",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L1248",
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
        index: 16508usize,
        id: "18c738d21822c5c7",
        pattern: "VCL-only attributes not supported on Compute services",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fastly/terraform-provider-fastly-beta/blob/c7f6596f7cef949a4af180c380412ee5a132de5d/internal/acceptance_tests/logging_https_test.go#L373",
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
        index: 16593usize,
        id: "1c072caa1fdffb55",
        pattern: "\"EventType\":\"client_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/ccl/testccl/authccl/auth_test.go#L560",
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
        index: 16618usize,
        id: "1cf30b4d94f548ba",
        pattern: "Invalid Import ID",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L249",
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
        index: 15970usize,
        id: "228cfbb90a42b1a7",
        pattern: "Invalid Attribute Combination",
        engine: "Go regexp (RE2)",
        url: "https://github.com/juju/terraform-provider-juju/blob/11375359b41d2010b80bd76f0459706f55665b63/internal/provider/resource_integration_test.go#L82",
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
        index: 16707usize,
        id: "29b425600377ff2f",
        pattern: "test error",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/util/hlc/hlc_test.go#L552",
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
        index: 16507usize,
        id: "3d1f2438fbfc0844",
        pattern: "Conflicting `gzip_level` and `compression_codec`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fastly/terraform-provider-fastly-beta/blob/c7f6596f7cef949a4af180c380412ee5a132de5d/internal/acceptance_tests/logging_https_test.go#L350",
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
        index: 16722usize,
        id: "3f45e142eeda97df",
        pattern: "@query map",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Chronicle20/atlas/blob/3b03c29058ff27d59b8a751b0b93dc8228fe196b/services/atlas-messages/atlas.com/messages/command/map/commands_test.go#L110",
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
        index: 15965usize,
        id: "3fe6e2835cac8b56",
        pattern: "Error: Insufficient destination_datasource blocks",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/terraform-provider-grafana/blob/4aa5643467c7ae40e0e41095c234302a5859c67f/internal/resources/slo/resource_slo_test.go#L840",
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
        index: 6766usize,
        id: "418c83b05522b11d",
        pattern: "\\.root\\.io",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/ospkg/rootio/supplier.go",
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
        index: 16160usize,
        id: "420f378fe2a2330e",
        pattern: "new size_in_gib should be greater than the existing one",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/elasticsan/elastic_san_volume_resource_test.go#L107",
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
        index: 15974usize,
        id: "4d1a1eec849198b1",
        pattern: "MATRIX_FAN_OUT_CONCURRENCY",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L115",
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
        index: 15964usize,
        id: "52ef24a1f379704c",
        pattern: "uid must be a non-empty string",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/terraform-provider-grafana/blob/4aa5643467c7ae40e0e41095c234302a5859c67f/internal/resources/slo/resource_slo_test.go#L836",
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
        index: 13013usize,
        id: "5a840a4311f63f2b",
        pattern: "__\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/abi/abigen/bind.go",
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
        index: 16366usize,
        id: "5ce3f9a9f1d5001c",
        pattern: "lines",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L45",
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
        index: 15966usize,
        id: "5eb3aeff7c6084a7",
        pattern: "Error: Unable to create SLO",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/terraform-provider-grafana/blob/4aa5643467c7ae40e0e41095c234302a5859c67f/internal/resources/slo/resource_slo_test.go#L844",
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
        index: 16065usize,
        id: "63868ee19035a948",
        pattern: "An argument named \"unexpected_attr\" is not expected here",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-fabric/blob/26b9bf1d40ab3bcbb1ca1e0f0187b59d31072559/internal/services/workspacera/data_workspace_role_assignments_test.go#L40",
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
        index: 15979usize,
        id: "66c7ab4017f6c3b9",
        pattern: "When boot_configuration_database_protection is enabled",
        engine: "Go regexp (RE2)",
        url: "https://github.com/CrowdStrike/terraform-provider-crowdstrike/blob/72c702ef9931adc30686ca020a3447df39212f0f/internal/prevention_policy/default_windows_policy_test.go#L215",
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
        index: 15980usize,
        id: "670a9504c70a70a0",
        pattern: "quarantine_non_executables_on_write requires detect_non_executables_on_write",
        engine: "Go regexp (RE2)",
        url: "https://github.com/CrowdStrike/terraform-provider-crowdstrike/blob/72c702ef9931adc30686ca020a3447df39212f0f/internal/prevention_policy/default_windows_policy_test.go#L237",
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
        index: 15957usize,
        id: "6bbf1e1cb0a43676",
        pattern: "\"invalid\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akuity/kargo/blob/5b02ab5e39c81f603bd0d8833dddc4ead7711ea8/pkg/controller/git/commit/semver_selector_test.go#L192",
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
        index: 4784usize,
        id: "7053f7c5db5fe225",
        pattern: "Copyright \\(C\\) YEAR by AUTHOR EMAIL",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/repository/license.go",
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
        index: 16075usize,
        id: "87e2e78e0bc241e0",
        pattern: "0\\.200 0\\.200 0\\.200 rg",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jclement/treekillbot/blob/6bced3ea5ee0213c06e75cb2c41971738387480e/internal/pdfout/canvas_test.go#L78",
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
        index: 16647usize,
        id: "98863f44f474fa40",
        pattern: "LaTeX Warning: There were undefined references",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L157",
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
        index: 16706usize,
        id: "9b3c215d9e82bddd",
        pattern: "HLC upper bound delta -100 should be positive",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/util/hlc/hlc_test.go#L546",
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
        index: 16365usize,
        id: "a74ac2b0c617d616",
        pattern: "wrong",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L32",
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
        index: 15963usize,
        id: "b05eac6313ad4f91",
        pattern: "Error:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/terraform-provider-grafana/blob/4aa5643467c7ae40e0e41095c234302a5859c67f/internal/resources/slo/resource_slo_test.go#L832",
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
        index: 16726usize,
        id: "b0bd91d2869dbae3",
        pattern: "VALIDATION_ACTION_INSPECT_NOT_ALLOWED",
        engine: "Go regexp (RE2)",
        url: "https://github.com/CheckPointSW/terraform-provider-checkpointsase/blob/595b6a177cf9c3d60f140d266ce23836c6979c8c/checkpointsase/resource_https_inspection_policy_test.go#L2108",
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
    fn setup_rust_d6b1ca692504317b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D6B1CA692504317B, GROUP_NAME, "count_rust_is_d6b1ca692504317b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6b1ca692504317b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6b1ca692504317b)]
    fn rust_d6b1ca692504317b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6b1ca692504317b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6b1ca692504317b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6B1CA692504317B,
        GROUP_NAME,
        "count_rust_is_d6b1ca692504317b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6b1ca692504317b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6b1ca692504317b)]
    fn reference_d6b1ca692504317b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6b1ca692504317b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df885db7db02bfbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DF885DB7DB02BFBE, GROUP_NAME, "count_rust_i_df885db7db02bfbe")]
    #[bench::empty(args = (0usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df885db7db02bfbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df885db7db02bfbe)]
    fn rust_df885db7db02bfbe(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df885db7db02bfbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df885db7db02bfbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF885DB7DB02BFBE,
        GROUP_NAME,
        "count_rust_i_df885db7db02bfbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df885db7db02bfbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df885db7db02bfbe)]
    fn reference_df885db7db02bfbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df885db7db02bfbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_003934191339461a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_003934191339461A, GROUP_NAME, "count_rust_bar_003934191339461a")]
    #[bench::empty(args = (0usize), setup = setup_rust_003934191339461a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_003934191339461a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_003934191339461a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_003934191339461a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_003934191339461a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_003934191339461a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_003934191339461a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_003934191339461a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_003934191339461a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_003934191339461a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_003934191339461a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_003934191339461a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_003934191339461a)]
    fn rust_003934191339461a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_003934191339461a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_003934191339461a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_003934191339461A,
        GROUP_NAME,
        "count_rust_bar_003934191339461a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_003934191339461a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_003934191339461a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_003934191339461a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_003934191339461a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_003934191339461a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_003934191339461a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_003934191339461a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_003934191339461a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_003934191339461a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_003934191339461a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_003934191339461a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_003934191339461a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_003934191339461a)]
    fn reference_003934191339461a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_003934191339461a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01495155c73b0dad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01495155C73B0DAD,
        GROUP_NAME,
        "count_rust_lines_elided_caveman_01495155c73b0dad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01495155c73b0dad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01495155c73b0dad)]
    fn rust_01495155c73b0dad(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01495155c73b0dad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01495155c73b0dad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01495155C73B0DAD,
        GROUP_NAME,
        "count_rust_lines_elided_caveman_01495155c73b0dad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01495155c73b0dad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01495155c73b0dad)]
    fn reference_01495155c73b0dad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01495155c73b0dad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09501a07b5de258f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09501A07B5DE258F,
        GROUP_NAME,
        "count_rust_pattern_09501a07b5de258f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09501a07b5de258f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09501a07b5de258f)]
    fn rust_09501a07b5de258f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09501a07b5de258f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09501a07b5de258f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09501A07B5DE258F,
        GROUP_NAME,
        "count_rust_pattern_09501a07b5de258f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09501a07b5de258f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09501a07b5de258f)]
    fn reference_09501a07b5de258f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09501a07b5de258f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14d6705f4ce58cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14D6705F4CE58CB6,
        GROUP_NAME,
        "count_rust_requires_dataverse_to_be_14d6705f4ce58cb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14d6705f4ce58cb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14d6705f4ce58cb6)]
    fn rust_14d6705f4ce58cb6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14d6705f4ce58cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14d6705f4ce58cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14D6705F4CE58CB6,
        GROUP_NAME,
        "count_rust_requires_dataverse_to_be_14d6705f4ce58cb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14d6705f4ce58cb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14d6705f4ce58cb6)]
    fn reference_14d6705f4ce58cb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14d6705f4ce58cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18c738d21822c5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18C738D21822C5C7,
        GROUP_NAME,
        "count_rust_vcl_only_attributes_not_18c738d21822c5c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18c738d21822c5c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18c738d21822c5c7)]
    fn rust_18c738d21822c5c7(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18c738d21822c5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c738d21822c5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C738D21822C5C7,
        GROUP_NAME,
        "count_rust_vcl_only_attributes_not_18c738d21822c5c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c738d21822c5c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c738d21822c5c7)]
    fn reference_18c738d21822c5c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c738d21822c5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c072caa1fdffb55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C072CAA1FDFFB55,
        GROUP_NAME,
        "count_rust_eventtype_client_1c072caa1fdffb55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c072caa1fdffb55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c072caa1fdffb55)]
    fn rust_1c072caa1fdffb55(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c072caa1fdffb55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c072caa1fdffb55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C072CAA1FDFFB55,
        GROUP_NAME,
        "count_rust_eventtype_client_1c072caa1fdffb55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c072caa1fdffb55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c072caa1fdffb55)]
    fn reference_1c072caa1fdffb55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c072caa1fdffb55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cf30b4d94f548ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CF30B4D94F548BA,
        GROUP_NAME,
        "count_rust_invalid_import_id_1cf30b4d94f548ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cf30b4d94f548ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cf30b4d94f548ba)]
    fn rust_1cf30b4d94f548ba(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cf30b4d94f548ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cf30b4d94f548ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CF30B4D94F548BA,
        GROUP_NAME,
        "count_rust_invalid_import_id_1cf30b4d94f548ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cf30b4d94f548ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cf30b4d94f548ba)]
    fn reference_1cf30b4d94f548ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cf30b4d94f548ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_228cfbb90a42b1a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_228CFBB90A42B1A7,
        GROUP_NAME,
        "count_rust_invalid_attribute_combinatio_228cfbb90a42b1a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_228cfbb90a42b1a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_228cfbb90a42b1a7)]
    fn rust_228cfbb90a42b1a7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_228cfbb90a42b1a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_228cfbb90a42b1a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_228CFBB90A42B1A7,
        GROUP_NAME,
        "count_rust_invalid_attribute_combinatio_228cfbb90a42b1a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_228cfbb90a42b1a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_228cfbb90a42b1a7)]
    fn reference_228cfbb90a42b1a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_228cfbb90a42b1a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b425600377ff2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29B425600377FF2F,
        GROUP_NAME,
        "count_rust_test_error_29b425600377ff2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b425600377ff2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b425600377ff2f)]
    fn rust_29b425600377ff2f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b425600377ff2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b425600377ff2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B425600377FF2F,
        GROUP_NAME,
        "count_rust_test_error_29b425600377ff2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b425600377ff2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b425600377ff2f)]
    fn reference_29b425600377ff2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b425600377ff2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d1f2438fbfc0844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D1F2438FBFC0844,
        GROUP_NAME,
        "count_rust_conflicting_gzip_level_and_3d1f2438fbfc0844"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d1f2438fbfc0844)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d1f2438fbfc0844)]
    fn rust_3d1f2438fbfc0844(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d1f2438fbfc0844"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d1f2438fbfc0844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D1F2438FBFC0844,
        GROUP_NAME,
        "count_rust_conflicting_gzip_level_and_3d1f2438fbfc0844"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d1f2438fbfc0844)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d1f2438fbfc0844)]
    fn reference_3d1f2438fbfc0844(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d1f2438fbfc0844"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f45e142eeda97df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F45E142EEDA97DF,
        GROUP_NAME,
        "count_rust_query_map_3f45e142eeda97df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f45e142eeda97df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f45e142eeda97df)]
    fn rust_3f45e142eeda97df(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f45e142eeda97df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f45e142eeda97df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F45E142EEDA97DF,
        GROUP_NAME,
        "count_rust_query_map_3f45e142eeda97df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f45e142eeda97df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f45e142eeda97df)]
    fn reference_3f45e142eeda97df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f45e142eeda97df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fe6e2835cac8b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FE6E2835CAC8B56,
        GROUP_NAME,
        "count_rust_error_insufficient_destinati_3fe6e2835cac8b56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fe6e2835cac8b56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fe6e2835cac8b56)]
    fn rust_3fe6e2835cac8b56(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fe6e2835cac8b56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fe6e2835cac8b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FE6E2835CAC8B56,
        GROUP_NAME,
        "count_rust_error_insufficient_destinati_3fe6e2835cac8b56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fe6e2835cac8b56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fe6e2835cac8b56)]
    fn reference_3fe6e2835cac8b56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fe6e2835cac8b56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_418c83b05522b11d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_418C83B05522B11D,
        GROUP_NAME,
        "count_rust_root_io_418c83b05522b11d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_418c83b05522b11d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_418c83b05522b11d)]
    fn rust_418c83b05522b11d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_418c83b05522b11d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_418c83b05522b11d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_418C83B05522B11D,
        GROUP_NAME,
        "count_rust_root_io_418c83b05522b11d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_418c83b05522b11d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_418c83b05522b11d)]
    fn reference_418c83b05522b11d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_418c83b05522b11d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_420f378fe2a2330e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_420F378FE2A2330E,
        GROUP_NAME,
        "count_rust_new_size_in_gib_420f378fe2a2330e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_420f378fe2a2330e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_420f378fe2a2330e)]
    fn rust_420f378fe2a2330e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_420f378fe2a2330e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_420f378fe2a2330e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_420F378FE2A2330E,
        GROUP_NAME,
        "count_rust_new_size_in_gib_420f378fe2a2330e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_420f378fe2a2330e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_420f378fe2a2330e)]
    fn reference_420f378fe2a2330e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_420f378fe2a2330e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d1a1eec849198b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D1A1EEC849198B1,
        GROUP_NAME,
        "count_rust_matrix_fan_out_concurrency_4d1a1eec849198b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d1a1eec849198b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d1a1eec849198b1)]
    fn rust_4d1a1eec849198b1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d1a1eec849198b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d1a1eec849198b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D1A1EEC849198B1,
        GROUP_NAME,
        "count_rust_matrix_fan_out_concurrency_4d1a1eec849198b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d1a1eec849198b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d1a1eec849198b1)]
    fn reference_4d1a1eec849198b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d1a1eec849198b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52ef24a1f379704c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52EF24A1F379704C,
        GROUP_NAME,
        "count_rust_uid_must_be_a_52ef24a1f379704c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52ef24a1f379704c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52ef24a1f379704c)]
    fn rust_52ef24a1f379704c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52ef24a1f379704c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52ef24a1f379704c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52EF24A1F379704C,
        GROUP_NAME,
        "count_rust_uid_must_be_a_52ef24a1f379704c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52ef24a1f379704c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52ef24a1f379704c)]
    fn reference_52ef24a1f379704c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52ef24a1f379704c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a840a4311f63f2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A840A4311F63F2B,
        GROUP_NAME,
        "count_rust_pattern_5a840a4311f63f2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a840a4311f63f2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a840a4311f63f2b)]
    fn rust_5a840a4311f63f2b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a840a4311f63f2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a840a4311f63f2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A840A4311F63F2B,
        GROUP_NAME,
        "count_rust_pattern_5a840a4311f63f2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a840a4311f63f2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a840a4311f63f2b)]
    fn reference_5a840a4311f63f2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a840a4311f63f2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce3f9a9f1d5001c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5CE3F9A9F1D5001C, GROUP_NAME, "count_rust_lines_5ce3f9a9f1d5001c")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce3f9a9f1d5001c)]
    fn rust_5ce3f9a9f1d5001c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce3f9a9f1d5001c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce3f9a9f1d5001c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE3F9A9F1D5001C,
        GROUP_NAME,
        "count_rust_lines_5ce3f9a9f1d5001c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce3f9a9f1d5001c)]
    fn reference_5ce3f9a9f1d5001c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce3f9a9f1d5001c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb3aeff7c6084a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB3AEFF7C6084A7,
        GROUP_NAME,
        "count_rust_error_unable_to_create_5eb3aeff7c6084a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb3aeff7c6084a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb3aeff7c6084a7)]
    fn rust_5eb3aeff7c6084a7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb3aeff7c6084a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb3aeff7c6084a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB3AEFF7C6084A7,
        GROUP_NAME,
        "count_rust_error_unable_to_create_5eb3aeff7c6084a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb3aeff7c6084a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb3aeff7c6084a7)]
    fn reference_5eb3aeff7c6084a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb3aeff7c6084a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63868ee19035a948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63868EE19035A948,
        GROUP_NAME,
        "count_rust_an_argument_named_unexpected_63868ee19035a948"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63868ee19035a948)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63868ee19035a948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63868ee19035a948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63868ee19035a948)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63868ee19035a948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63868ee19035a948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63868ee19035a948)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63868ee19035a948)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63868ee19035a948)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63868ee19035a948)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63868ee19035a948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63868ee19035a948)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63868ee19035a948)]
    fn rust_63868ee19035a948(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63868ee19035a948"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63868ee19035a948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63868EE19035A948,
        GROUP_NAME,
        "count_rust_an_argument_named_unexpected_63868ee19035a948"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63868ee19035a948)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63868ee19035a948)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63868ee19035a948)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63868ee19035a948)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63868ee19035a948)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63868ee19035a948)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63868ee19035a948)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63868ee19035a948)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63868ee19035a948)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63868ee19035a948)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63868ee19035a948)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63868ee19035a948)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63868ee19035a948)]
    fn reference_63868ee19035a948(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63868ee19035a948"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66c7ab4017f6c3b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66C7AB4017F6C3B9,
        GROUP_NAME,
        "count_rust_when_boot_configuration_data_66c7ab4017f6c3b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66c7ab4017f6c3b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66c7ab4017f6c3b9)]
    fn rust_66c7ab4017f6c3b9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66c7ab4017f6c3b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66c7ab4017f6c3b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66C7AB4017F6C3B9,
        GROUP_NAME,
        "count_rust_when_boot_configuration_data_66c7ab4017f6c3b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66c7ab4017f6c3b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66c7ab4017f6c3b9)]
    fn reference_66c7ab4017f6c3b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66c7ab4017f6c3b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_670a9504c70a70a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_670A9504C70A70A0,
        GROUP_NAME,
        "count_rust_quarantine_non_executables_o_670a9504c70a70a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_670a9504c70a70a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_670a9504c70a70a0)]
    fn rust_670a9504c70a70a0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_670a9504c70a70a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_670a9504c70a70a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_670A9504C70A70A0,
        GROUP_NAME,
        "count_rust_quarantine_non_executables_o_670a9504c70a70a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_670a9504c70a70a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_670a9504c70a70a0)]
    fn reference_670a9504c70a70a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_670a9504c70a70a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bbf1e1cb0a43676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BBF1E1CB0A43676,
        GROUP_NAME,
        "count_rust_invalid_6bbf1e1cb0a43676"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bbf1e1cb0a43676)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bbf1e1cb0a43676)]
    fn rust_6bbf1e1cb0a43676(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bbf1e1cb0a43676"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bbf1e1cb0a43676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BBF1E1CB0A43676,
        GROUP_NAME,
        "count_rust_invalid_6bbf1e1cb0a43676"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bbf1e1cb0a43676)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bbf1e1cb0a43676)]
    fn reference_6bbf1e1cb0a43676(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bbf1e1cb0a43676"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7053f7c5db5fe225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7053F7C5DB5FE225,
        GROUP_NAME,
        "count_rust_copyright_c_year_by_7053f7c5db5fe225"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7053f7c5db5fe225)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7053f7c5db5fe225)]
    fn rust_7053f7c5db5fe225(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7053f7c5db5fe225"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7053f7c5db5fe225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7053F7C5DB5FE225,
        GROUP_NAME,
        "count_rust_copyright_c_year_by_7053f7c5db5fe225"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7053f7c5db5fe225)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7053f7c5db5fe225)]
    fn reference_7053f7c5db5fe225(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7053f7c5db5fe225"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87e2e78e0bc241e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87E2E78E0BC241E0,
        GROUP_NAME,
        "count_rust_0_200_0_200_87e2e78e0bc241e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87e2e78e0bc241e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87e2e78e0bc241e0)]
    fn rust_87e2e78e0bc241e0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87e2e78e0bc241e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87e2e78e0bc241e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87E2E78E0BC241E0,
        GROUP_NAME,
        "count_rust_0_200_0_200_87e2e78e0bc241e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87e2e78e0bc241e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87e2e78e0bc241e0)]
    fn reference_87e2e78e0bc241e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87e2e78e0bc241e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98863f44f474fa40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98863F44F474FA40,
        GROUP_NAME,
        "count_rust_latex_warning_there_were_98863f44f474fa40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98863f44f474fa40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98863f44f474fa40)]
    fn rust_98863f44f474fa40(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98863f44f474fa40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98863f44f474fa40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98863F44F474FA40,
        GROUP_NAME,
        "count_rust_latex_warning_there_were_98863f44f474fa40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98863f44f474fa40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98863f44f474fa40)]
    fn reference_98863f44f474fa40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98863f44f474fa40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b3c215d9e82bddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B3C215D9E82BDDD,
        GROUP_NAME,
        "count_rust_hlc_upper_bound_delta_9b3c215d9e82bddd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b3c215d9e82bddd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b3c215d9e82bddd)]
    fn rust_9b3c215d9e82bddd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b3c215d9e82bddd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b3c215d9e82bddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B3C215D9E82BDDD,
        GROUP_NAME,
        "count_rust_hlc_upper_bound_delta_9b3c215d9e82bddd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b3c215d9e82bddd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b3c215d9e82bddd)]
    fn reference_9b3c215d9e82bddd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b3c215d9e82bddd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a74ac2b0c617d616(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A74AC2B0C617D616, GROUP_NAME, "count_rust_wrong_a74ac2b0c617d616")]
    #[bench::empty(args = (0usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a74ac2b0c617d616)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a74ac2b0c617d616)]
    fn rust_a74ac2b0c617d616(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a74ac2b0c617d616"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74ac2b0c617d616(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74AC2B0C617D616,
        GROUP_NAME,
        "count_rust_wrong_a74ac2b0c617d616"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74ac2b0c617d616)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74ac2b0c617d616)]
    fn reference_a74ac2b0c617d616(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74ac2b0c617d616"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b05eac6313ad4f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B05EAC6313AD4F91, GROUP_NAME, "count_rust_error_b05eac6313ad4f91")]
    #[bench::empty(args = (0usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b05eac6313ad4f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b05eac6313ad4f91)]
    fn rust_b05eac6313ad4f91(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b05eac6313ad4f91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b05eac6313ad4f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B05EAC6313AD4F91,
        GROUP_NAME,
        "count_rust_error_b05eac6313ad4f91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b05eac6313ad4f91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b05eac6313ad4f91)]
    fn reference_b05eac6313ad4f91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b05eac6313ad4f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0bd91d2869dbae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0BD91D2869DBAE3,
        GROUP_NAME,
        "count_rust_validation_action_inspect_no_b0bd91d2869dbae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0bd91d2869dbae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0bd91d2869dbae3)]
    fn rust_b0bd91d2869dbae3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0bd91d2869dbae3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0bd91d2869dbae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0BD91D2869DBAE3,
        GROUP_NAME,
        "count_rust_validation_action_inspect_no_b0bd91d2869dbae3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0bd91d2869dbae3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0bd91d2869dbae3)]
    fn reference_b0bd91d2869dbae3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0bd91d2869dbae3"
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
                criterion::BenchmarkId::new(RUST_D6B1CA692504317B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6b1ca692504317b(regime);
                    bencher.iter(|| rust_d6b1ca692504317b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6B1CA692504317B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6b1ca692504317b(regime);
                    bencher.iter(|| reference_d6b1ca692504317b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF885DB7DB02BFBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df885db7db02bfbe(regime);
                    bencher.iter(|| rust_df885db7db02bfbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF885DB7DB02BFBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df885db7db02bfbe(regime);
                    bencher.iter(|| reference_df885db7db02bfbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_003934191339461A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_003934191339461a(regime);
                    bencher.iter(|| rust_003934191339461a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_003934191339461A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_003934191339461a(regime);
                    bencher.iter(|| reference_003934191339461a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01495155C73B0DAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01495155c73b0dad(regime);
                    bencher.iter(|| rust_01495155c73b0dad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01495155C73B0DAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01495155c73b0dad(regime);
                    bencher.iter(|| reference_01495155c73b0dad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09501A07B5DE258F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09501a07b5de258f(regime);
                    bencher.iter(|| rust_09501a07b5de258f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09501A07B5DE258F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09501a07b5de258f(regime);
                    bencher.iter(|| reference_09501a07b5de258f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14D6705F4CE58CB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14d6705f4ce58cb6(regime);
                    bencher.iter(|| rust_14d6705f4ce58cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14D6705F4CE58CB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14d6705f4ce58cb6(regime);
                    bencher.iter(|| reference_14d6705f4ce58cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18C738D21822C5C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18c738d21822c5c7(regime);
                    bencher.iter(|| rust_18c738d21822c5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C738D21822C5C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c738d21822c5c7(regime);
                    bencher.iter(|| reference_18c738d21822c5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C072CAA1FDFFB55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c072caa1fdffb55(regime);
                    bencher.iter(|| rust_1c072caa1fdffb55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C072CAA1FDFFB55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c072caa1fdffb55(regime);
                    bencher.iter(|| reference_1c072caa1fdffb55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CF30B4D94F548BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cf30b4d94f548ba(regime);
                    bencher.iter(|| rust_1cf30b4d94f548ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CF30B4D94F548BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cf30b4d94f548ba(regime);
                    bencher.iter(|| reference_1cf30b4d94f548ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_228CFBB90A42B1A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_228cfbb90a42b1a7(regime);
                    bencher.iter(|| rust_228cfbb90a42b1a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_228CFBB90A42B1A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_228cfbb90a42b1a7(regime);
                    bencher.iter(|| reference_228cfbb90a42b1a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B425600377FF2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b425600377ff2f(regime);
                    bencher.iter(|| rust_29b425600377ff2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B425600377FF2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b425600377ff2f(regime);
                    bencher.iter(|| reference_29b425600377ff2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D1F2438FBFC0844.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d1f2438fbfc0844(regime);
                    bencher.iter(|| rust_3d1f2438fbfc0844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D1F2438FBFC0844.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d1f2438fbfc0844(regime);
                    bencher.iter(|| reference_3d1f2438fbfc0844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F45E142EEDA97DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f45e142eeda97df(regime);
                    bencher.iter(|| rust_3f45e142eeda97df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F45E142EEDA97DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f45e142eeda97df(regime);
                    bencher.iter(|| reference_3f45e142eeda97df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FE6E2835CAC8B56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fe6e2835cac8b56(regime);
                    bencher.iter(|| rust_3fe6e2835cac8b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FE6E2835CAC8B56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fe6e2835cac8b56(regime);
                    bencher.iter(|| reference_3fe6e2835cac8b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_418C83B05522B11D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_418c83b05522b11d(regime);
                    bencher.iter(|| rust_418c83b05522b11d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_418C83B05522B11D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_418c83b05522b11d(regime);
                    bencher.iter(|| reference_418c83b05522b11d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_420F378FE2A2330E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_420f378fe2a2330e(regime);
                    bencher.iter(|| rust_420f378fe2a2330e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_420F378FE2A2330E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_420f378fe2a2330e(regime);
                    bencher.iter(|| reference_420f378fe2a2330e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D1A1EEC849198B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d1a1eec849198b1(regime);
                    bencher.iter(|| rust_4d1a1eec849198b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D1A1EEC849198B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d1a1eec849198b1(regime);
                    bencher.iter(|| reference_4d1a1eec849198b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52EF24A1F379704C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52ef24a1f379704c(regime);
                    bencher.iter(|| rust_52ef24a1f379704c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52EF24A1F379704C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52ef24a1f379704c(regime);
                    bencher.iter(|| reference_52ef24a1f379704c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A840A4311F63F2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a840a4311f63f2b(regime);
                    bencher.iter(|| rust_5a840a4311f63f2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A840A4311F63F2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a840a4311f63f2b(regime);
                    bencher.iter(|| reference_5a840a4311f63f2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE3F9A9F1D5001C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce3f9a9f1d5001c(regime);
                    bencher.iter(|| rust_5ce3f9a9f1d5001c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE3F9A9F1D5001C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce3f9a9f1d5001c(regime);
                    bencher.iter(|| reference_5ce3f9a9f1d5001c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB3AEFF7C6084A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb3aeff7c6084a7(regime);
                    bencher.iter(|| rust_5eb3aeff7c6084a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB3AEFF7C6084A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb3aeff7c6084a7(regime);
                    bencher.iter(|| reference_5eb3aeff7c6084a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63868EE19035A948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63868ee19035a948(regime);
                    bencher.iter(|| rust_63868ee19035a948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63868EE19035A948.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63868ee19035a948(regime);
                    bencher.iter(|| reference_63868ee19035a948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66C7AB4017F6C3B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66c7ab4017f6c3b9(regime);
                    bencher.iter(|| rust_66c7ab4017f6c3b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66C7AB4017F6C3B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66c7ab4017f6c3b9(regime);
                    bencher.iter(|| reference_66c7ab4017f6c3b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_670A9504C70A70A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_670a9504c70a70a0(regime);
                    bencher.iter(|| rust_670a9504c70a70a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_670A9504C70A70A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_670a9504c70a70a0(regime);
                    bencher.iter(|| reference_670a9504c70a70a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BBF1E1CB0A43676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bbf1e1cb0a43676(regime);
                    bencher.iter(|| rust_6bbf1e1cb0a43676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BBF1E1CB0A43676.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bbf1e1cb0a43676(regime);
                    bencher.iter(|| reference_6bbf1e1cb0a43676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7053F7C5DB5FE225.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7053f7c5db5fe225(regime);
                    bencher.iter(|| rust_7053f7c5db5fe225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7053F7C5DB5FE225.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7053f7c5db5fe225(regime);
                    bencher.iter(|| reference_7053f7c5db5fe225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87E2E78E0BC241E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87e2e78e0bc241e0(regime);
                    bencher.iter(|| rust_87e2e78e0bc241e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87E2E78E0BC241E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87e2e78e0bc241e0(regime);
                    bencher.iter(|| reference_87e2e78e0bc241e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98863F44F474FA40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98863f44f474fa40(regime);
                    bencher.iter(|| rust_98863f44f474fa40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98863F44F474FA40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98863f44f474fa40(regime);
                    bencher.iter(|| reference_98863f44f474fa40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B3C215D9E82BDDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b3c215d9e82bddd(regime);
                    bencher.iter(|| rust_9b3c215d9e82bddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B3C215D9E82BDDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b3c215d9e82bddd(regime);
                    bencher.iter(|| reference_9b3c215d9e82bddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A74AC2B0C617D616.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a74ac2b0c617d616(regime);
                    bencher.iter(|| rust_a74ac2b0c617d616(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74AC2B0C617D616.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74ac2b0c617d616(regime);
                    bencher.iter(|| reference_a74ac2b0c617d616(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B05EAC6313AD4F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b05eac6313ad4f91(regime);
                    bencher.iter(|| rust_b05eac6313ad4f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B05EAC6313AD4F91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b05eac6313ad4f91(regime);
                    bencher.iter(|| reference_b05eac6313ad4f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0BD91D2869DBAE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0bd91d2869dbae3(regime);
                    bencher.iter(|| rust_b0bd91d2869dbae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0BD91D2869DBAE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0bd91d2869dbae3(regime);
                    bencher.iter(|| reference_b0bd91d2869dbae3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D6B1CA692504317B , REFERENCE_D6B1CA692504317B , RUST_DF885DB7DB02BFBE , REFERENCE_DF885DB7DB02BFBE , RUST_003934191339461A , REFERENCE_003934191339461A , RUST_01495155C73B0DAD , REFERENCE_01495155C73B0DAD , RUST_09501A07B5DE258F , REFERENCE_09501A07B5DE258F , RUST_14D6705F4CE58CB6 , REFERENCE_14D6705F4CE58CB6 , RUST_18C738D21822C5C7 , REFERENCE_18C738D21822C5C7 , RUST_1C072CAA1FDFFB55 , REFERENCE_1C072CAA1FDFFB55 , RUST_1CF30B4D94F548BA , REFERENCE_1CF30B4D94F548BA , RUST_228CFBB90A42B1A7 , REFERENCE_228CFBB90A42B1A7 , RUST_29B425600377FF2F , REFERENCE_29B425600377FF2F , RUST_3D1F2438FBFC0844 , REFERENCE_3D1F2438FBFC0844 , RUST_3F45E142EEDA97DF , REFERENCE_3F45E142EEDA97DF , RUST_3FE6E2835CAC8B56 , REFERENCE_3FE6E2835CAC8B56 , RUST_418C83B05522B11D , REFERENCE_418C83B05522B11D , RUST_420F378FE2A2330E , REFERENCE_420F378FE2A2330E , RUST_4D1A1EEC849198B1 , REFERENCE_4D1A1EEC849198B1 , RUST_52EF24A1F379704C , REFERENCE_52EF24A1F379704C , RUST_5A840A4311F63F2B , REFERENCE_5A840A4311F63F2B , RUST_5CE3F9A9F1D5001C , REFERENCE_5CE3F9A9F1D5001C , RUST_5EB3AEFF7C6084A7 , REFERENCE_5EB3AEFF7C6084A7 , RUST_63868EE19035A948 , REFERENCE_63868EE19035A948 , RUST_66C7AB4017F6C3B9 , REFERENCE_66C7AB4017F6C3B9 , RUST_670A9504C70A70A0 , REFERENCE_670A9504C70A70A0 , RUST_6BBF1E1CB0A43676 , REFERENCE_6BBF1E1CB0A43676 , RUST_7053F7C5DB5FE225 , REFERENCE_7053F7C5DB5FE225 , RUST_87E2E78E0BC241E0 , REFERENCE_87E2E78E0BC241E0 , RUST_98863F44F474FA40 , REFERENCE_98863F44F474FA40 , RUST_9B3C215D9E82BDDD , REFERENCE_9B3C215D9E82BDDD , RUST_A74AC2B0C617D616 , REFERENCE_A74AC2B0C617D616 , RUST_B05EAC6313AD4F91 , REFERENCE_B05EAC6313AD4F91 , RUST_B0BD91D2869DBAE3 , REFERENCE_B0BD91D2869DBAE3] , } , } ,);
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
