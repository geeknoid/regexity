//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_literal_ascii_001";
regexity::regex!(Native0, "write", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "write", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "is not deployed on server", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "is not deployed on server", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "is NOT in set ", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "is NOT in set ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Not Found", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Not Found", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Missing required argument", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Missing required argument", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "api error NoSuchBucket: The specified bucket does not exist",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "api error NoSuchBucket: The specified bucket does not exist",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Invalid Solution Checker Rule Override",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Invalid Solution Checker Rule Override",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "quarantine_non_executables_on_write requires quarantine_and_security_center_registration",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "quarantine_non_executables_on_write requires quarantine_and_security_center_registration",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "foo", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "foo", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "doesn't have managed", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "doesn't have managed", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "already being monitored", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "already being monitored", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "environment_name must not be empty", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "environment_name must not be empty", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "was not provisioned using batch mode, and cannot be read by this data source",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "was not provisioned using batch mode, and cannot be read by this data source",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "client_session_end", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "client_session_end", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "in an environment group", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "in an environment group", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Error creating service", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Error creating service", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "remove", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "remove", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 16370usize,
        id: "b93a12b0d06caefc",
        pattern: "write",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L130",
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
        index: 16620usize,
        id: "c3a481bfdf109e3a",
        pattern: "is not deployed on server",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L747",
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
        index: 15697usize,
        id: "c453baced23752e1",
        pattern: "is NOT in set ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/e72c2715ade37738aa5c029e8de5285cbe1c9441/pkg/proxy/ipvs/ipset/ipset.go#L346",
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
        index: 15996usize,
        id: "c66aaa662761137a",
        pattern: "Not Found",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-awscc/blob/471e5ed64fdfa7e8c24454971f3c828c572b3dd4/internal/aws/textract/adapter_singular_data_source_gen_test.go#L33",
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
        index: 15995usize,
        id: "c9808ca3520ba7af",
        pattern: "Missing required argument",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-awscc/blob/471e5ed64fdfa7e8c24454971f3c828c572b3dd4/internal/aws/textract/adapter_singular_data_source_gen_test.go#L22",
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
        index: 16358usize,
        id: "c9917dd4e8abf849",
        pattern: "api error NoSuchBucket: The specified bucket does not exist",
        engine: "Go regexp (RE2)",
        url: "https://github.com/scaleway/terraform-provider-scaleway/blob/753034ac2a06af0a264aa97f5a40970dc14192ef/internal/services/object/bucket_acl_test.go#L272",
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
        index: 16069usize,
        id: "ca0ee3906a41fcd6",
        pattern: "Invalid Solution Checker Rule Override",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L1204",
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
        index: 15981usize,
        id: "d7253664f3f3fbf6",
        pattern: "quarantine_non_executables_on_write requires quarantine_and_security_center_registration",
        engine: "Go regexp (RE2)",
        url: "https://github.com/CrowdStrike/terraform-provider-crowdstrike/blob/72c702ef9931adc30686ca020a3447df39212f0f/internal/prevention_policy/default_windows_policy_test.go#L247",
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
        index: 16154usize,
        id: "dcb27518fed9d577",
        pattern: "foo",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gotenberg/gotenberg/blob/0b16b0ab34e6016cd8c05ed998bfd56ba422229e/pkg/gotenberg/flags_test.go#L805",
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
        index: 16071usize,
        id: "e0168a604794eed4",
        pattern: "doesn't have managed",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L1297",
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
        index: 16705usize,
        id: "e1b970ad5ae93bff",
        pattern: "already being monitored",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/util/hlc/hlc_test.go#L219",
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
        index: 16621usize,
        id: "e20d3f13a8f02fb0",
        pattern: "environment_name must not be empty",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L797",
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
        index: 16596usize,
        id: "ebde7262843f23e1",
        pattern: "was not provisioned using batch mode, and cannot be read by this data source",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/cdn/cdn_frontdoor_batch_rule_set_data_source_test.go#L41",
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
        index: 16594usize,
        id: "f0e5f399a977f5e3",
        pattern: "client_session_end",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/ccl/testccl/authccl/auth_test.go#L760",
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
        index: 16067usize,
        id: "f242c184b99d4623",
        pattern: "in an environment group",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L887",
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
        index: 16624usize,
        id: "f58086b2d6e72f4f",
        pattern: "Error creating service",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L1209",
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
        index: 16368usize,
        id: "fff83d536a1d457d",
        pattern: "remove",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L84",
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
];
mod measurements {
    use super::*;
    fn setup_rust_b93a12b0d06caefc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B93A12B0D06CAEFC, GROUP_NAME, "count_rust_write_b93a12b0d06caefc")]
    #[bench::empty(args = (0usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b93a12b0d06caefc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b93a12b0d06caefc)]
    fn rust_b93a12b0d06caefc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b93a12b0d06caefc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b93a12b0d06caefc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B93A12B0D06CAEFC,
        GROUP_NAME,
        "count_rust_write_b93a12b0d06caefc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b93a12b0d06caefc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b93a12b0d06caefc)]
    fn reference_b93a12b0d06caefc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b93a12b0d06caefc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3a481bfdf109e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3A481BFDF109E3A,
        GROUP_NAME,
        "count_rust_is_not_deployed_on_c3a481bfdf109e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3a481bfdf109e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3a481bfdf109e3a)]
    fn rust_c3a481bfdf109e3a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3a481bfdf109e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3a481bfdf109e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3A481BFDF109E3A,
        GROUP_NAME,
        "count_rust_is_not_deployed_on_c3a481bfdf109e3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3a481bfdf109e3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3a481bfdf109e3a)]
    fn reference_c3a481bfdf109e3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3a481bfdf109e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c453baced23752e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C453BACED23752E1,
        GROUP_NAME,
        "count_rust_is_not_in_set_c453baced23752e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c453baced23752e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c453baced23752e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c453baced23752e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c453baced23752e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c453baced23752e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c453baced23752e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c453baced23752e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c453baced23752e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c453baced23752e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c453baced23752e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c453baced23752e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c453baced23752e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c453baced23752e1)]
    fn rust_c453baced23752e1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c453baced23752e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c453baced23752e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C453BACED23752E1,
        GROUP_NAME,
        "count_rust_is_not_in_set_c453baced23752e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c453baced23752e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c453baced23752e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c453baced23752e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c453baced23752e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c453baced23752e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c453baced23752e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c453baced23752e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c453baced23752e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c453baced23752e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c453baced23752e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c453baced23752e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c453baced23752e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c453baced23752e1)]
    fn reference_c453baced23752e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c453baced23752e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c66aaa662761137a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C66AAA662761137A,
        GROUP_NAME,
        "count_rust_not_found_c66aaa662761137a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c66aaa662761137a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c66aaa662761137a)]
    fn rust_c66aaa662761137a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c66aaa662761137a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c66aaa662761137a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C66AAA662761137A,
        GROUP_NAME,
        "count_rust_not_found_c66aaa662761137a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c66aaa662761137a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c66aaa662761137a)]
    fn reference_c66aaa662761137a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c66aaa662761137a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9808ca3520ba7af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9808CA3520BA7AF,
        GROUP_NAME,
        "count_rust_missing_required_argument_c9808ca3520ba7af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9808ca3520ba7af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9808ca3520ba7af)]
    fn rust_c9808ca3520ba7af(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9808ca3520ba7af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9808ca3520ba7af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9808CA3520BA7AF,
        GROUP_NAME,
        "count_rust_missing_required_argument_c9808ca3520ba7af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9808ca3520ba7af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9808ca3520ba7af)]
    fn reference_c9808ca3520ba7af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9808ca3520ba7af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9917dd4e8abf849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9917DD4E8ABF849,
        GROUP_NAME,
        "count_rust_api_error_nosuchbucket_the_c9917dd4e8abf849"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9917dd4e8abf849)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9917dd4e8abf849)]
    fn rust_c9917dd4e8abf849(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9917dd4e8abf849"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9917dd4e8abf849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9917DD4E8ABF849,
        GROUP_NAME,
        "count_rust_api_error_nosuchbucket_the_c9917dd4e8abf849"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9917dd4e8abf849)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9917dd4e8abf849)]
    fn reference_c9917dd4e8abf849(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9917dd4e8abf849"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca0ee3906a41fcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA0EE3906A41FCD6,
        GROUP_NAME,
        "count_rust_invalid_solution_checker_rul_ca0ee3906a41fcd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca0ee3906a41fcd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca0ee3906a41fcd6)]
    fn rust_ca0ee3906a41fcd6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca0ee3906a41fcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca0ee3906a41fcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA0EE3906A41FCD6,
        GROUP_NAME,
        "count_rust_invalid_solution_checker_rul_ca0ee3906a41fcd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca0ee3906a41fcd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca0ee3906a41fcd6)]
    fn reference_ca0ee3906a41fcd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca0ee3906a41fcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7253664f3f3fbf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7253664F3F3FBF6,
        GROUP_NAME,
        "count_rust_quarantine_non_executables_o_d7253664f3f3fbf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7253664f3f3fbf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7253664f3f3fbf6)]
    fn rust_d7253664f3f3fbf6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7253664f3f3fbf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7253664f3f3fbf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7253664F3F3FBF6,
        GROUP_NAME,
        "count_rust_quarantine_non_executables_o_d7253664f3f3fbf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7253664f3f3fbf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7253664f3f3fbf6)]
    fn reference_d7253664f3f3fbf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7253664f3f3fbf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcb27518fed9d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DCB27518FED9D577, GROUP_NAME, "count_rust_foo_dcb27518fed9d577")]
    #[bench::empty(args = (0usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcb27518fed9d577)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcb27518fed9d577)]
    fn rust_dcb27518fed9d577(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcb27518fed9d577"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcb27518fed9d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCB27518FED9D577,
        GROUP_NAME,
        "count_rust_foo_dcb27518fed9d577"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcb27518fed9d577)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcb27518fed9d577)]
    fn reference_dcb27518fed9d577(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcb27518fed9d577"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0168a604794eed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0168A604794EED4,
        GROUP_NAME,
        "count_rust_doesn_t_have_managed_e0168a604794eed4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0168a604794eed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0168a604794eed4)]
    fn rust_e0168a604794eed4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0168a604794eed4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0168a604794eed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0168A604794EED4,
        GROUP_NAME,
        "count_rust_doesn_t_have_managed_e0168a604794eed4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0168a604794eed4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0168a604794eed4)]
    fn reference_e0168a604794eed4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0168a604794eed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1b970ad5ae93bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1B970AD5AE93BFF,
        GROUP_NAME,
        "count_rust_already_being_monitored_e1b970ad5ae93bff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1b970ad5ae93bff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1b970ad5ae93bff)]
    fn rust_e1b970ad5ae93bff(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1b970ad5ae93bff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1b970ad5ae93bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1B970AD5AE93BFF,
        GROUP_NAME,
        "count_rust_already_being_monitored_e1b970ad5ae93bff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1b970ad5ae93bff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1b970ad5ae93bff)]
    fn reference_e1b970ad5ae93bff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1b970ad5ae93bff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e20d3f13a8f02fb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E20D3F13A8F02FB0,
        GROUP_NAME,
        "count_rust_environment_name_must_not_e20d3f13a8f02fb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e20d3f13a8f02fb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e20d3f13a8f02fb0)]
    fn rust_e20d3f13a8f02fb0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e20d3f13a8f02fb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e20d3f13a8f02fb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E20D3F13A8F02FB0,
        GROUP_NAME,
        "count_rust_environment_name_must_not_e20d3f13a8f02fb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e20d3f13a8f02fb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e20d3f13a8f02fb0)]
    fn reference_e20d3f13a8f02fb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e20d3f13a8f02fb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebde7262843f23e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBDE7262843F23E1,
        GROUP_NAME,
        "count_rust_was_not_provisioned_using_ebde7262843f23e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebde7262843f23e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebde7262843f23e1)]
    fn rust_ebde7262843f23e1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebde7262843f23e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebde7262843f23e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBDE7262843F23E1,
        GROUP_NAME,
        "count_rust_was_not_provisioned_using_ebde7262843f23e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebde7262843f23e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebde7262843f23e1)]
    fn reference_ebde7262843f23e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebde7262843f23e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0e5f399a977f5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0E5F399A977F5E3,
        GROUP_NAME,
        "count_rust_client_session_end_f0e5f399a977f5e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0e5f399a977f5e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0e5f399a977f5e3)]
    fn rust_f0e5f399a977f5e3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0e5f399a977f5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0e5f399a977f5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0E5F399A977F5E3,
        GROUP_NAME,
        "count_rust_client_session_end_f0e5f399a977f5e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0e5f399a977f5e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0e5f399a977f5e3)]
    fn reference_f0e5f399a977f5e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0e5f399a977f5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f242c184b99d4623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F242C184B99D4623,
        GROUP_NAME,
        "count_rust_in_an_environment_group_f242c184b99d4623"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f242c184b99d4623)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f242c184b99d4623)]
    fn rust_f242c184b99d4623(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f242c184b99d4623"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f242c184b99d4623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F242C184B99D4623,
        GROUP_NAME,
        "count_rust_in_an_environment_group_f242c184b99d4623"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f242c184b99d4623)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f242c184b99d4623)]
    fn reference_f242c184b99d4623(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f242c184b99d4623"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f58086b2d6e72f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F58086B2D6E72F4F,
        GROUP_NAME,
        "count_rust_error_creating_service_f58086b2d6e72f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f58086b2d6e72f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f58086b2d6e72f4f)]
    fn rust_f58086b2d6e72f4f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f58086b2d6e72f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f58086b2d6e72f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F58086B2D6E72F4F,
        GROUP_NAME,
        "count_rust_error_creating_service_f58086b2d6e72f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f58086b2d6e72f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f58086b2d6e72f4f)]
    fn reference_f58086b2d6e72f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f58086b2d6e72f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fff83d536a1d457d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFF83D536A1D457D,
        GROUP_NAME,
        "count_rust_remove_fff83d536a1d457d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fff83d536a1d457d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fff83d536a1d457d)]
    fn rust_fff83d536a1d457d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fff83d536a1d457d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fff83d536a1d457d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFF83D536A1D457D,
        GROUP_NAME,
        "count_rust_remove_fff83d536a1d457d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fff83d536a1d457d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fff83d536a1d457d)]
    fn reference_fff83d536a1d457d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fff83d536a1d457d"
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
                criterion::BenchmarkId::new(RUST_B93A12B0D06CAEFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b93a12b0d06caefc(regime);
                    bencher.iter(|| rust_b93a12b0d06caefc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B93A12B0D06CAEFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b93a12b0d06caefc(regime);
                    bencher.iter(|| reference_b93a12b0d06caefc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3A481BFDF109E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3a481bfdf109e3a(regime);
                    bencher.iter(|| rust_c3a481bfdf109e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3A481BFDF109E3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3a481bfdf109e3a(regime);
                    bencher.iter(|| reference_c3a481bfdf109e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C453BACED23752E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c453baced23752e1(regime);
                    bencher.iter(|| rust_c453baced23752e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C453BACED23752E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c453baced23752e1(regime);
                    bencher.iter(|| reference_c453baced23752e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C66AAA662761137A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c66aaa662761137a(regime);
                    bencher.iter(|| rust_c66aaa662761137a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C66AAA662761137A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c66aaa662761137a(regime);
                    bencher.iter(|| reference_c66aaa662761137a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9808CA3520BA7AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9808ca3520ba7af(regime);
                    bencher.iter(|| rust_c9808ca3520ba7af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9808CA3520BA7AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9808ca3520ba7af(regime);
                    bencher.iter(|| reference_c9808ca3520ba7af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9917DD4E8ABF849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9917dd4e8abf849(regime);
                    bencher.iter(|| rust_c9917dd4e8abf849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9917DD4E8ABF849.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9917dd4e8abf849(regime);
                    bencher.iter(|| reference_c9917dd4e8abf849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA0EE3906A41FCD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca0ee3906a41fcd6(regime);
                    bencher.iter(|| rust_ca0ee3906a41fcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA0EE3906A41FCD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca0ee3906a41fcd6(regime);
                    bencher.iter(|| reference_ca0ee3906a41fcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7253664F3F3FBF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7253664f3f3fbf6(regime);
                    bencher.iter(|| rust_d7253664f3f3fbf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7253664F3F3FBF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7253664f3f3fbf6(regime);
                    bencher.iter(|| reference_d7253664f3f3fbf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCB27518FED9D577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcb27518fed9d577(regime);
                    bencher.iter(|| rust_dcb27518fed9d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCB27518FED9D577.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcb27518fed9d577(regime);
                    bencher.iter(|| reference_dcb27518fed9d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0168A604794EED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0168a604794eed4(regime);
                    bencher.iter(|| rust_e0168a604794eed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0168A604794EED4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0168a604794eed4(regime);
                    bencher.iter(|| reference_e0168a604794eed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1B970AD5AE93BFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1b970ad5ae93bff(regime);
                    bencher.iter(|| rust_e1b970ad5ae93bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1B970AD5AE93BFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1b970ad5ae93bff(regime);
                    bencher.iter(|| reference_e1b970ad5ae93bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E20D3F13A8F02FB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e20d3f13a8f02fb0(regime);
                    bencher.iter(|| rust_e20d3f13a8f02fb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E20D3F13A8F02FB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e20d3f13a8f02fb0(regime);
                    bencher.iter(|| reference_e20d3f13a8f02fb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBDE7262843F23E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebde7262843f23e1(regime);
                    bencher.iter(|| rust_ebde7262843f23e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBDE7262843F23E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebde7262843f23e1(regime);
                    bencher.iter(|| reference_ebde7262843f23e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0E5F399A977F5E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0e5f399a977f5e3(regime);
                    bencher.iter(|| rust_f0e5f399a977f5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0E5F399A977F5E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0e5f399a977f5e3(regime);
                    bencher.iter(|| reference_f0e5f399a977f5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F242C184B99D4623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f242c184b99d4623(regime);
                    bencher.iter(|| rust_f242c184b99d4623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F242C184B99D4623.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f242c184b99d4623(regime);
                    bencher.iter(|| reference_f242c184b99d4623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F58086B2D6E72F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f58086b2d6e72f4f(regime);
                    bencher.iter(|| rust_f58086b2d6e72f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F58086B2D6E72F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f58086b2d6e72f4f(regime);
                    bencher.iter(|| reference_f58086b2d6e72f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFF83D536A1D457D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fff83d536a1d457d(regime);
                    bencher.iter(|| rust_fff83d536a1d457d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFF83D536A1D457D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fff83d536a1d457d(regime);
                    bencher.iter(|| reference_fff83d536a1d457d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B93A12B0D06CAEFC , REFERENCE_B93A12B0D06CAEFC , RUST_C3A481BFDF109E3A , REFERENCE_C3A481BFDF109E3A , RUST_C453BACED23752E1 , REFERENCE_C453BACED23752E1 , RUST_C66AAA662761137A , REFERENCE_C66AAA662761137A , RUST_C9808CA3520BA7AF , REFERENCE_C9808CA3520BA7AF , RUST_C9917DD4E8ABF849 , REFERENCE_C9917DD4E8ABF849 , RUST_CA0EE3906A41FCD6 , REFERENCE_CA0EE3906A41FCD6 , RUST_D7253664F3F3FBF6 , REFERENCE_D7253664F3F3FBF6 , RUST_DCB27518FED9D577 , REFERENCE_DCB27518FED9D577 , RUST_E0168A604794EED4 , REFERENCE_E0168A604794EED4 , RUST_E1B970AD5AE93BFF , REFERENCE_E1B970AD5AE93BFF , RUST_E20D3F13A8F02FB0 , REFERENCE_E20D3F13A8F02FB0 , RUST_EBDE7262843F23E1 , REFERENCE_EBDE7262843F23E1 , RUST_F0E5F399A977F5E3 , REFERENCE_F0E5F399A977F5E3 , RUST_F242C184B99D4623 , REFERENCE_F242C184B99D4623 , RUST_F58086B2D6E72F4F , REFERENCE_F58086B2D6E72F4F , RUST_FFF83D536A1D457D , REFERENCE_FFF83D536A1D457D] , } , } ,);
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
