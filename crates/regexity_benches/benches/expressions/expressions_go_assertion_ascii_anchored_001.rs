//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_assertion_ascii_anchored_001";
regexity::regex!(Native0, "^/pki/root/sign-self-issued$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^/pki/root/sign-self-issued$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^v1\\.0\\.0$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^v1\\.0\\.0$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^/sys/replication/primary/secondary-token$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^/sys/replication/primary/secondary-token$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^/pki/root$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^/pki/root$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^/sys/step-down$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^/sys/step-down$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^/sys/replication/performance/primary/secondary-token$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^/sys/replication/performance/primary/secondary-token$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^/sys/leases$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^/sys/leases$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^/sys/remount$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^/sys/remount$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^/sys/audit$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^/sys/audit$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^/sys/seal$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^/sys/seal$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^/sys/replication/dr/primary/secondary-token$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^/sys/replication/dr/primary/secondary-token$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^/sys/replication/reindex$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^/sys/replication/reindex$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^/sys/rotate$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^/sys/rotate$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^v2\\.0\\.0$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^v2\\.0\\.0$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^/$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^/$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^/sys/config/oauth-resource-server$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^/sys/config/oauth-resource-server$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^/sys/config/auditing/request-headers$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^/sys/config/auditing/request-headers$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^/auth/token/revoke-orphan$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^/auth/token/revoke-orphan$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^/sys/reporting/scan$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^/sys/reporting/scan$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\\\\\$begin:math:display$^\\\\$end:math:display$+\\$begin:math:display$^\\\\$end:math:display$+",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\\\\\$begin:math:display$^\\\\$end:math:display$+\\$begin:math:display$^\\\\$end:math:display$+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?m)^#", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?m)^#", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\bbot\\b", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\bbot\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\bNAME\\b", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\bNAME\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\bNOT\\b", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\bNOT\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bforbidden\\b", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bforbidden\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\bEND\\b", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\bEND\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\bunauthorized\\b", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\bunauthorized\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "-$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "-$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "</div>$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "</div>$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.txt$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.txt$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "</p>$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "</p>$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15652usize,
        id: "3891200d517f6718",
        pattern: "^/pki/root/sign-self-issued$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L20",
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
        index: 15955usize,
        id: "38bc529703cd5f34",
        pattern: "^v1\\.0\\.0$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akuity/kargo/blob/5b02ab5e39c81f603bd0d8833dddc4ead7711ea8/pkg/controller/git/commit/semver_selector_test.go#L152",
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
        index: 15664usize,
        id: "40dae8b7484b641e",
        pattern: "^/sys/replication/primary/secondary-token$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L57",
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
        index: 15651usize,
        id: "4bc78bf05c10c4cd",
        pattern: "^/pki/root$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L19",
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
        index: 15661usize,
        id: "4fb14987f83e5feb",
        pattern: "^/sys/step-down$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L51",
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
        index: 15663usize,
        id: "52c4b44bd4f9a72d",
        pattern: "^/sys/replication/performance/primary/secondary-token$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L56",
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
        index: 15657usize,
        id: "5df27b8e1ddd1b39",
        pattern: "^/sys/leases$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L33",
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
        index: 15658usize,
        id: "6a29a8d89301464e",
        pattern: "^/sys/remount$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L46",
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
        index: 15653usize,
        id: "6ec19d808d75acc1",
        pattern: "^/sys/audit$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L21",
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
        index: 15660usize,
        id: "783ddd4a36d1fa77",
        pattern: "^/sys/seal$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L50",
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
        index: 15662usize,
        id: "852273d70091f757",
        pattern: "^/sys/replication/dr/primary/secondary-token$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L55",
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
        index: 15665usize,
        id: "8ffccdc3a3cf1606",
        pattern: "^/sys/replication/reindex$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L58",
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
        index: 15659usize,
        id: "a17695ebfc4d4e61",
        pattern: "^/sys/rotate$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L49",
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
        index: 15956usize,
        id: "b408d5e5bf00b313",
        pattern: "^v2\\.0\\.0$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akuity/kargo/blob/5b02ab5e39c81f603bd0d8833dddc4ead7711ea8/pkg/controller/git/commit/semver_selector_test.go#L162",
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
        index: 15645usize,
        id: "c2d5361a12807bca",
        pattern: "^/$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L57",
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
        index: 15667usize,
        id: "dd2b165664293f1d",
        pattern: "^/sys/config/oauth-resource-server$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L65",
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
        index: 15654usize,
        id: "e0844efc9e5ee35d",
        pattern: "^/sys/config/auditing/request-headers$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L26",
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
        index: 15650usize,
        id: "e8934d45816a00c6",
        pattern: "^/auth/token/revoke-orphan$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L18",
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
        index: 15666usize,
        id: "f71b67e2197701da",
        pattern: "^/sys/reporting/scan$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L61",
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
        index: 16092usize,
        id: "924895f02580e5c7",
        pattern: "^\\\\\\$begin:math:display$^\\\\$end:math:display$+\\$begin:math:display$^\\\\$end:math:display$+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/docker/mcp-gateway/blob/a21c0ac1c1e7a9f01a4b713a40d9a3b4c32d722b/pkg/eval/paths.go#L16",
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
        index: 1656usize,
        id: "c118b2cc0df0e9c5",
        pattern: "(?m)^#",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/hack/apidiff-changelog/main.go",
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
        index: 16616usize,
        id: "0f1754ac6005084a",
        pattern: "\\bbot\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pug-sh/pug/blob/6968d645272b272a38e8e691d3491f1ee7c536c7/internal/core/insights/rollup_test.go#L886",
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
        index: 15752usize,
        id: "26560ab18de13382",
        pattern: "\\bNAME\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/godefs.go#L101",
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
        index: 16627usize,
        id: "38bf6537df4f8b86",
        pattern: "\\bNOT\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/WonderForgeLabs/gooey/blob/a257fc9f7a42a383c847e1fddc3b7e8c50964508/reviewprompt_test.go#L159",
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
        index: 15800usize,
        id: "b8d1ef0325cb0b4a",
        pattern: "\\bforbidden\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L394",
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
        index: 7772usize,
        id: "cf201a2e6a004e3a",
        pattern: "\\bEND\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/plugins/database/postgresql/postgresql.go",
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
        index: 15801usize,
        id: "e0eba6f912f0464f",
        pattern: "\\bunauthorized\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L395",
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
        index: 16088usize,
        id: "07d01e07b497f174",
        pattern: "-$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/network/validate/virtual_network_rule_name.go#L16",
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
        index: 4282usize,
        id: "0f9d89616c78c7b5",
        pattern: "</div>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 16719usize,
        id: "1150bf87a360f05b",
        pattern: "\\.txt$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lc1993929/goProjects/blob/5472a02aad5014d8413761011e23326405913c23/pkg/mod/github.com/spf13/afero@v1.9.2/ro_regexp_test.go#L54",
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
        index: 4285usize,
        id: "77cf049671a6007e",
        pattern: "</p>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 15703usize,
        id: "af64134c86024a01",
        pattern: "^",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/e72c2715ade37738aa5c029e8de5285cbe1c9441/staging/src/k8s.io/component-base/metrics/api/v1/config.go#L33",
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
    fn setup_rust_3891200d517f6718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3891200D517F6718,
        GROUP_NAME,
        "count_rust_pki_root_sign_self_3891200d517f6718"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3891200d517f6718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3891200d517f6718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3891200d517f6718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3891200d517f6718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3891200d517f6718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3891200d517f6718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3891200d517f6718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3891200d517f6718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3891200d517f6718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3891200d517f6718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3891200d517f6718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3891200d517f6718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3891200d517f6718)]
    fn rust_3891200d517f6718(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3891200d517f6718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3891200d517f6718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3891200D517F6718,
        GROUP_NAME,
        "count_rust_pki_root_sign_self_3891200d517f6718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3891200d517f6718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3891200d517f6718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3891200d517f6718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3891200d517f6718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3891200d517f6718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3891200d517f6718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3891200d517f6718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3891200d517f6718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3891200d517f6718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3891200d517f6718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3891200d517f6718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3891200d517f6718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3891200d517f6718)]
    fn reference_3891200d517f6718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3891200d517f6718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38bc529703cd5f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38BC529703CD5F34,
        GROUP_NAME,
        "count_rust_v1_0_0_38bc529703cd5f34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38bc529703cd5f34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38bc529703cd5f34)]
    fn rust_38bc529703cd5f34(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38bc529703cd5f34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38bc529703cd5f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38BC529703CD5F34,
        GROUP_NAME,
        "count_rust_v1_0_0_38bc529703cd5f34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38bc529703cd5f34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38bc529703cd5f34)]
    fn reference_38bc529703cd5f34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38bc529703cd5f34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40dae8b7484b641e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40DAE8B7484B641E,
        GROUP_NAME,
        "count_rust_sys_replication_primary_seco_40dae8b7484b641e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40dae8b7484b641e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40dae8b7484b641e)]
    fn rust_40dae8b7484b641e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40dae8b7484b641e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40dae8b7484b641e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40DAE8B7484B641E,
        GROUP_NAME,
        "count_rust_sys_replication_primary_seco_40dae8b7484b641e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40dae8b7484b641e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40dae8b7484b641e)]
    fn reference_40dae8b7484b641e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40dae8b7484b641e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc78bf05c10c4cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BC78BF05C10C4CD,
        GROUP_NAME,
        "count_rust_pki_root_4bc78bf05c10c4cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc78bf05c10c4cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc78bf05c10c4cd)]
    fn rust_4bc78bf05c10c4cd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc78bf05c10c4cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc78bf05c10c4cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC78BF05C10C4CD,
        GROUP_NAME,
        "count_rust_pki_root_4bc78bf05c10c4cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc78bf05c10c4cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc78bf05c10c4cd)]
    fn reference_4bc78bf05c10c4cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc78bf05c10c4cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fb14987f83e5feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FB14987F83E5FEB,
        GROUP_NAME,
        "count_rust_sys_step_down_4fb14987f83e5feb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fb14987f83e5feb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fb14987f83e5feb)]
    fn rust_4fb14987f83e5feb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fb14987f83e5feb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fb14987f83e5feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FB14987F83E5FEB,
        GROUP_NAME,
        "count_rust_sys_step_down_4fb14987f83e5feb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fb14987f83e5feb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fb14987f83e5feb)]
    fn reference_4fb14987f83e5feb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fb14987f83e5feb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52c4b44bd4f9a72d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52C4B44BD4F9A72D,
        GROUP_NAME,
        "count_rust_sys_replication_performance_52c4b44bd4f9a72d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52c4b44bd4f9a72d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52c4b44bd4f9a72d)]
    fn rust_52c4b44bd4f9a72d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52c4b44bd4f9a72d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52c4b44bd4f9a72d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52C4B44BD4F9A72D,
        GROUP_NAME,
        "count_rust_sys_replication_performance_52c4b44bd4f9a72d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52c4b44bd4f9a72d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52c4b44bd4f9a72d)]
    fn reference_52c4b44bd4f9a72d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52c4b44bd4f9a72d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5df27b8e1ddd1b39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DF27B8E1DDD1B39,
        GROUP_NAME,
        "count_rust_sys_leases_5df27b8e1ddd1b39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5df27b8e1ddd1b39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5df27b8e1ddd1b39)]
    fn rust_5df27b8e1ddd1b39(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5df27b8e1ddd1b39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5df27b8e1ddd1b39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DF27B8E1DDD1B39,
        GROUP_NAME,
        "count_rust_sys_leases_5df27b8e1ddd1b39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5df27b8e1ddd1b39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5df27b8e1ddd1b39)]
    fn reference_5df27b8e1ddd1b39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5df27b8e1ddd1b39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a29a8d89301464e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A29A8D89301464E,
        GROUP_NAME,
        "count_rust_sys_remount_6a29a8d89301464e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a29a8d89301464e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a29a8d89301464e)]
    fn rust_6a29a8d89301464e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a29a8d89301464e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a29a8d89301464e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A29A8D89301464E,
        GROUP_NAME,
        "count_rust_sys_remount_6a29a8d89301464e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a29a8d89301464e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a29a8d89301464e)]
    fn reference_6a29a8d89301464e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a29a8d89301464e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ec19d808d75acc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EC19D808D75ACC1,
        GROUP_NAME,
        "count_rust_sys_audit_6ec19d808d75acc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ec19d808d75acc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ec19d808d75acc1)]
    fn rust_6ec19d808d75acc1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ec19d808d75acc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ec19d808d75acc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EC19D808D75ACC1,
        GROUP_NAME,
        "count_rust_sys_audit_6ec19d808d75acc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ec19d808d75acc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ec19d808d75acc1)]
    fn reference_6ec19d808d75acc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ec19d808d75acc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_783ddd4a36d1fa77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_783DDD4A36D1FA77,
        GROUP_NAME,
        "count_rust_sys_seal_783ddd4a36d1fa77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_783ddd4a36d1fa77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_783ddd4a36d1fa77)]
    fn rust_783ddd4a36d1fa77(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_783ddd4a36d1fa77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_783ddd4a36d1fa77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_783DDD4A36D1FA77,
        GROUP_NAME,
        "count_rust_sys_seal_783ddd4a36d1fa77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_783ddd4a36d1fa77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_783ddd4a36d1fa77)]
    fn reference_783ddd4a36d1fa77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_783ddd4a36d1fa77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_852273d70091f757(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_852273D70091F757,
        GROUP_NAME,
        "count_rust_sys_replication_dr_primary_852273d70091f757"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_852273d70091f757)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_852273d70091f757)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_852273d70091f757)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_852273d70091f757)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_852273d70091f757)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_852273d70091f757)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_852273d70091f757)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_852273d70091f757)]
    #[bench::space_run(args = (8usize), setup = setup_rust_852273d70091f757)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_852273d70091f757)]
    #[bench::alternating(args = (10usize), setup = setup_rust_852273d70091f757)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_852273d70091f757)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_852273d70091f757)]
    fn rust_852273d70091f757(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_852273d70091f757"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_852273d70091f757(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_852273D70091F757,
        GROUP_NAME,
        "count_rust_sys_replication_dr_primary_852273d70091f757"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_852273d70091f757)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_852273d70091f757)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_852273d70091f757)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_852273d70091f757)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_852273d70091f757)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_852273d70091f757)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_852273d70091f757)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_852273d70091f757)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_852273d70091f757)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_852273d70091f757)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_852273d70091f757)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_852273d70091f757)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_852273d70091f757)]
    fn reference_852273d70091f757(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_852273d70091f757"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ffccdc3a3cf1606(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FFCCDC3A3CF1606,
        GROUP_NAME,
        "count_rust_sys_replication_reindex_8ffccdc3a3cf1606"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ffccdc3a3cf1606)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ffccdc3a3cf1606)]
    fn rust_8ffccdc3a3cf1606(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ffccdc3a3cf1606"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ffccdc3a3cf1606(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FFCCDC3A3CF1606,
        GROUP_NAME,
        "count_rust_sys_replication_reindex_8ffccdc3a3cf1606"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ffccdc3a3cf1606)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ffccdc3a3cf1606)]
    fn reference_8ffccdc3a3cf1606(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ffccdc3a3cf1606"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a17695ebfc4d4e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A17695EBFC4D4E61,
        GROUP_NAME,
        "count_rust_sys_rotate_a17695ebfc4d4e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a17695ebfc4d4e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a17695ebfc4d4e61)]
    fn rust_a17695ebfc4d4e61(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a17695ebfc4d4e61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a17695ebfc4d4e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A17695EBFC4D4E61,
        GROUP_NAME,
        "count_rust_sys_rotate_a17695ebfc4d4e61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a17695ebfc4d4e61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a17695ebfc4d4e61)]
    fn reference_a17695ebfc4d4e61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a17695ebfc4d4e61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b408d5e5bf00b313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B408D5E5BF00B313,
        GROUP_NAME,
        "count_rust_v2_0_0_b408d5e5bf00b313"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b408d5e5bf00b313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b408d5e5bf00b313)]
    fn rust_b408d5e5bf00b313(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b408d5e5bf00b313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b408d5e5bf00b313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B408D5E5BF00B313,
        GROUP_NAME,
        "count_rust_v2_0_0_b408d5e5bf00b313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b408d5e5bf00b313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b408d5e5bf00b313)]
    fn reference_b408d5e5bf00b313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b408d5e5bf00b313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2d5361a12807bca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2D5361A12807BCA,
        GROUP_NAME,
        "count_rust_pattern_c2d5361a12807bca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2d5361a12807bca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2d5361a12807bca)]
    fn rust_c2d5361a12807bca(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2d5361a12807bca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2d5361a12807bca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2D5361A12807BCA,
        GROUP_NAME,
        "count_rust_pattern_c2d5361a12807bca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2d5361a12807bca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2d5361a12807bca)]
    fn reference_c2d5361a12807bca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2d5361a12807bca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd2b165664293f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD2B165664293F1D,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_dd2b165664293f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd2b165664293f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd2b165664293f1d)]
    fn rust_dd2b165664293f1d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd2b165664293f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd2b165664293f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD2B165664293F1D,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_dd2b165664293f1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd2b165664293f1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd2b165664293f1d)]
    fn reference_dd2b165664293f1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd2b165664293f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0844efc9e5ee35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0844EFC9E5EE35D,
        GROUP_NAME,
        "count_rust_sys_config_auditing_request_e0844efc9e5ee35d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0844efc9e5ee35d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0844efc9e5ee35d)]
    fn rust_e0844efc9e5ee35d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0844efc9e5ee35d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0844efc9e5ee35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0844EFC9E5EE35D,
        GROUP_NAME,
        "count_rust_sys_config_auditing_request_e0844efc9e5ee35d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0844efc9e5ee35d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0844efc9e5ee35d)]
    fn reference_e0844efc9e5ee35d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0844efc9e5ee35d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8934d45816a00c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8934D45816A00C6,
        GROUP_NAME,
        "count_rust_auth_token_revoke_orphan_e8934d45816a00c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8934d45816a00c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8934d45816a00c6)]
    fn rust_e8934d45816a00c6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8934d45816a00c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8934d45816a00c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8934D45816A00C6,
        GROUP_NAME,
        "count_rust_auth_token_revoke_orphan_e8934d45816a00c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8934d45816a00c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8934d45816a00c6)]
    fn reference_e8934d45816a00c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8934d45816a00c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f71b67e2197701da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F71B67E2197701DA,
        GROUP_NAME,
        "count_rust_sys_reporting_scan_f71b67e2197701da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f71b67e2197701da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f71b67e2197701da)]
    fn rust_f71b67e2197701da(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f71b67e2197701da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f71b67e2197701da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F71B67E2197701DA,
        GROUP_NAME,
        "count_rust_sys_reporting_scan_f71b67e2197701da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f71b67e2197701da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f71b67e2197701da)]
    fn reference_f71b67e2197701da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f71b67e2197701da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_924895f02580e5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_924895F02580E5C7,
        GROUP_NAME,
        "count_rust_begin_math_display_end_924895f02580e5c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_924895f02580e5c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_924895f02580e5c7)]
    fn rust_924895f02580e5c7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_924895f02580e5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_924895f02580e5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_924895F02580E5C7,
        GROUP_NAME,
        "count_rust_begin_math_display_end_924895f02580e5c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_924895f02580e5c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_924895f02580e5c7)]
    fn reference_924895f02580e5c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_924895f02580e5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c118b2cc0df0e9c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C118B2CC0DF0E9C5, GROUP_NAME, "count_rust_m_c118b2cc0df0e9c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c118b2cc0df0e9c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c118b2cc0df0e9c5)]
    fn rust_c118b2cc0df0e9c5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c118b2cc0df0e9c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c118b2cc0df0e9c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C118B2CC0DF0E9C5,
        GROUP_NAME,
        "count_rust_m_c118b2cc0df0e9c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c118b2cc0df0e9c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c118b2cc0df0e9c5)]
    fn reference_c118b2cc0df0e9c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c118b2cc0df0e9c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f1754ac6005084a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F1754AC6005084A,
        GROUP_NAME,
        "count_rust_bbot_b_0f1754ac6005084a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f1754ac6005084a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f1754ac6005084a)]
    fn rust_0f1754ac6005084a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f1754ac6005084a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f1754ac6005084a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F1754AC6005084A,
        GROUP_NAME,
        "count_rust_bbot_b_0f1754ac6005084a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f1754ac6005084a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f1754ac6005084a)]
    fn reference_0f1754ac6005084a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f1754ac6005084a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26560ab18de13382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26560AB18DE13382,
        GROUP_NAME,
        "count_rust_bname_b_26560ab18de13382"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26560ab18de13382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26560ab18de13382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26560ab18de13382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26560ab18de13382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26560ab18de13382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26560ab18de13382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26560ab18de13382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26560ab18de13382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26560ab18de13382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26560ab18de13382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26560ab18de13382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26560ab18de13382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26560ab18de13382)]
    fn rust_26560ab18de13382(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26560ab18de13382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26560ab18de13382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26560AB18DE13382,
        GROUP_NAME,
        "count_rust_bname_b_26560ab18de13382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26560ab18de13382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26560ab18de13382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26560ab18de13382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26560ab18de13382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26560ab18de13382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26560ab18de13382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26560ab18de13382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26560ab18de13382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26560ab18de13382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26560ab18de13382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26560ab18de13382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26560ab18de13382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26560ab18de13382)]
    fn reference_26560ab18de13382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26560ab18de13382"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38bf6537df4f8b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38BF6537DF4F8B86,
        GROUP_NAME,
        "count_rust_bnot_b_38bf6537df4f8b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38bf6537df4f8b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38bf6537df4f8b86)]
    fn rust_38bf6537df4f8b86(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38bf6537df4f8b86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38bf6537df4f8b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38BF6537DF4F8B86,
        GROUP_NAME,
        "count_rust_bnot_b_38bf6537df4f8b86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38bf6537df4f8b86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38bf6537df4f8b86)]
    fn reference_38bf6537df4f8b86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38bf6537df4f8b86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8d1ef0325cb0b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8D1EF0325CB0B4A,
        GROUP_NAME,
        "count_rust_bforbidden_b_b8d1ef0325cb0b4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8d1ef0325cb0b4a)]
    fn rust_b8d1ef0325cb0b4a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8d1ef0325cb0b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8d1ef0325cb0b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8D1EF0325CB0B4A,
        GROUP_NAME,
        "count_rust_bforbidden_b_b8d1ef0325cb0b4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8d1ef0325cb0b4a)]
    fn reference_b8d1ef0325cb0b4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8d1ef0325cb0b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf201a2e6a004e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF201A2E6A004E3A,
        GROUP_NAME,
        "count_rust_bend_b_cf201a2e6a004e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf201a2e6a004e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf201a2e6a004e3a)]
    fn rust_cf201a2e6a004e3a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf201a2e6a004e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf201a2e6a004e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF201A2E6A004E3A,
        GROUP_NAME,
        "count_rust_bend_b_cf201a2e6a004e3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf201a2e6a004e3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf201a2e6a004e3a)]
    fn reference_cf201a2e6a004e3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf201a2e6a004e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0eba6f912f0464f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0EBA6F912F0464F,
        GROUP_NAME,
        "count_rust_bunauthorized_b_e0eba6f912f0464f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0eba6f912f0464f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0eba6f912f0464f)]
    fn rust_e0eba6f912f0464f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0eba6f912f0464f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0eba6f912f0464f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0EBA6F912F0464F,
        GROUP_NAME,
        "count_rust_bunauthorized_b_e0eba6f912f0464f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0eba6f912f0464f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0eba6f912f0464f)]
    fn reference_e0eba6f912f0464f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0eba6f912f0464f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d01e07b497f174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D01E07B497F174,
        GROUP_NAME,
        "count_rust_pattern_07d01e07b497f174"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d01e07b497f174)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d01e07b497f174)]
    fn rust_07d01e07b497f174(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d01e07b497f174"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d01e07b497f174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D01E07B497F174,
        GROUP_NAME,
        "count_rust_pattern_07d01e07b497f174"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d01e07b497f174)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d01e07b497f174)]
    fn reference_07d01e07b497f174(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d01e07b497f174"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f9d89616c78c7b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F9D89616C78C7B5, GROUP_NAME, "count_rust_div_0f9d89616c78c7b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f9d89616c78c7b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f9d89616c78c7b5)]
    fn rust_0f9d89616c78c7b5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f9d89616c78c7b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f9d89616c78c7b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F9D89616C78C7B5,
        GROUP_NAME,
        "count_rust_div_0f9d89616c78c7b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f9d89616c78c7b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f9d89616c78c7b5)]
    fn reference_0f9d89616c78c7b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f9d89616c78c7b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1150bf87a360f05b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1150BF87A360F05B, GROUP_NAME, "count_rust_txt_1150bf87a360f05b")]
    #[bench::empty(args = (0usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1150bf87a360f05b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1150bf87a360f05b)]
    fn rust_1150bf87a360f05b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1150bf87a360f05b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1150bf87a360f05b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1150BF87A360F05B,
        GROUP_NAME,
        "count_rust_txt_1150bf87a360f05b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1150bf87a360f05b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1150bf87a360f05b)]
    fn reference_1150bf87a360f05b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1150bf87a360f05b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77cf049671a6007e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77CF049671A6007E, GROUP_NAME, "count_rust_p_77cf049671a6007e")]
    #[bench::empty(args = (0usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77cf049671a6007e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77cf049671a6007e)]
    fn rust_77cf049671a6007e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77cf049671a6007e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77cf049671a6007e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77CF049671A6007E,
        GROUP_NAME,
        "count_rust_p_77cf049671a6007e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77cf049671a6007e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77cf049671a6007e)]
    fn reference_77cf049671a6007e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77cf049671a6007e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af64134c86024a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF64134C86024A01,
        GROUP_NAME,
        "count_rust_pattern_af64134c86024a01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af64134c86024a01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af64134c86024a01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af64134c86024a01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af64134c86024a01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af64134c86024a01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af64134c86024a01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af64134c86024a01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af64134c86024a01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af64134c86024a01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af64134c86024a01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af64134c86024a01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af64134c86024a01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af64134c86024a01)]
    fn rust_af64134c86024a01(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af64134c86024a01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af64134c86024a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF64134C86024A01,
        GROUP_NAME,
        "count_rust_pattern_af64134c86024a01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af64134c86024a01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af64134c86024a01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af64134c86024a01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af64134c86024a01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af64134c86024a01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af64134c86024a01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af64134c86024a01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af64134c86024a01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af64134c86024a01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af64134c86024a01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af64134c86024a01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af64134c86024a01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af64134c86024a01)]
    fn reference_af64134c86024a01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af64134c86024a01"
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
                criterion::BenchmarkId::new(RUST_3891200D517F6718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3891200d517f6718(regime);
                    bencher.iter(|| rust_3891200d517f6718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3891200D517F6718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3891200d517f6718(regime);
                    bencher.iter(|| reference_3891200d517f6718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38BC529703CD5F34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38bc529703cd5f34(regime);
                    bencher.iter(|| rust_38bc529703cd5f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38BC529703CD5F34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38bc529703cd5f34(regime);
                    bencher.iter(|| reference_38bc529703cd5f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40DAE8B7484B641E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40dae8b7484b641e(regime);
                    bencher.iter(|| rust_40dae8b7484b641e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40DAE8B7484B641E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40dae8b7484b641e(regime);
                    bencher.iter(|| reference_40dae8b7484b641e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC78BF05C10C4CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc78bf05c10c4cd(regime);
                    bencher.iter(|| rust_4bc78bf05c10c4cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC78BF05C10C4CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc78bf05c10c4cd(regime);
                    bencher.iter(|| reference_4bc78bf05c10c4cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FB14987F83E5FEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fb14987f83e5feb(regime);
                    bencher.iter(|| rust_4fb14987f83e5feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FB14987F83E5FEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fb14987f83e5feb(regime);
                    bencher.iter(|| reference_4fb14987f83e5feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52C4B44BD4F9A72D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52c4b44bd4f9a72d(regime);
                    bencher.iter(|| rust_52c4b44bd4f9a72d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52C4B44BD4F9A72D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52c4b44bd4f9a72d(regime);
                    bencher.iter(|| reference_52c4b44bd4f9a72d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DF27B8E1DDD1B39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5df27b8e1ddd1b39(regime);
                    bencher.iter(|| rust_5df27b8e1ddd1b39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DF27B8E1DDD1B39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5df27b8e1ddd1b39(regime);
                    bencher.iter(|| reference_5df27b8e1ddd1b39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A29A8D89301464E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a29a8d89301464e(regime);
                    bencher.iter(|| rust_6a29a8d89301464e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A29A8D89301464E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a29a8d89301464e(regime);
                    bencher.iter(|| reference_6a29a8d89301464e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EC19D808D75ACC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ec19d808d75acc1(regime);
                    bencher.iter(|| rust_6ec19d808d75acc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EC19D808D75ACC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ec19d808d75acc1(regime);
                    bencher.iter(|| reference_6ec19d808d75acc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_783DDD4A36D1FA77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_783ddd4a36d1fa77(regime);
                    bencher.iter(|| rust_783ddd4a36d1fa77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_783DDD4A36D1FA77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_783ddd4a36d1fa77(regime);
                    bencher.iter(|| reference_783ddd4a36d1fa77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_852273D70091F757.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_852273d70091f757(regime);
                    bencher.iter(|| rust_852273d70091f757(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_852273D70091F757.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_852273d70091f757(regime);
                    bencher.iter(|| reference_852273d70091f757(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FFCCDC3A3CF1606.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ffccdc3a3cf1606(regime);
                    bencher.iter(|| rust_8ffccdc3a3cf1606(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FFCCDC3A3CF1606.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ffccdc3a3cf1606(regime);
                    bencher.iter(|| reference_8ffccdc3a3cf1606(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A17695EBFC4D4E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a17695ebfc4d4e61(regime);
                    bencher.iter(|| rust_a17695ebfc4d4e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A17695EBFC4D4E61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a17695ebfc4d4e61(regime);
                    bencher.iter(|| reference_a17695ebfc4d4e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B408D5E5BF00B313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b408d5e5bf00b313(regime);
                    bencher.iter(|| rust_b408d5e5bf00b313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B408D5E5BF00B313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b408d5e5bf00b313(regime);
                    bencher.iter(|| reference_b408d5e5bf00b313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2D5361A12807BCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2d5361a12807bca(regime);
                    bencher.iter(|| rust_c2d5361a12807bca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2D5361A12807BCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2d5361a12807bca(regime);
                    bencher.iter(|| reference_c2d5361a12807bca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD2B165664293F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd2b165664293f1d(regime);
                    bencher.iter(|| rust_dd2b165664293f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD2B165664293F1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd2b165664293f1d(regime);
                    bencher.iter(|| reference_dd2b165664293f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0844EFC9E5EE35D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0844efc9e5ee35d(regime);
                    bencher.iter(|| rust_e0844efc9e5ee35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0844EFC9E5EE35D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0844efc9e5ee35d(regime);
                    bencher.iter(|| reference_e0844efc9e5ee35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8934D45816A00C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8934d45816a00c6(regime);
                    bencher.iter(|| rust_e8934d45816a00c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8934D45816A00C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8934d45816a00c6(regime);
                    bencher.iter(|| reference_e8934d45816a00c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F71B67E2197701DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f71b67e2197701da(regime);
                    bencher.iter(|| rust_f71b67e2197701da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F71B67E2197701DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f71b67e2197701da(regime);
                    bencher.iter(|| reference_f71b67e2197701da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_924895F02580E5C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_924895f02580e5c7(regime);
                    bencher.iter(|| rust_924895f02580e5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_924895F02580E5C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_924895f02580e5c7(regime);
                    bencher.iter(|| reference_924895f02580e5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C118B2CC0DF0E9C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c118b2cc0df0e9c5(regime);
                    bencher.iter(|| rust_c118b2cc0df0e9c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C118B2CC0DF0E9C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c118b2cc0df0e9c5(regime);
                    bencher.iter(|| reference_c118b2cc0df0e9c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F1754AC6005084A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f1754ac6005084a(regime);
                    bencher.iter(|| rust_0f1754ac6005084a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F1754AC6005084A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f1754ac6005084a(regime);
                    bencher.iter(|| reference_0f1754ac6005084a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26560AB18DE13382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26560ab18de13382(regime);
                    bencher.iter(|| rust_26560ab18de13382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26560AB18DE13382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26560ab18de13382(regime);
                    bencher.iter(|| reference_26560ab18de13382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38BF6537DF4F8B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38bf6537df4f8b86(regime);
                    bencher.iter(|| rust_38bf6537df4f8b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38BF6537DF4F8B86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38bf6537df4f8b86(regime);
                    bencher.iter(|| reference_38bf6537df4f8b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8D1EF0325CB0B4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8d1ef0325cb0b4a(regime);
                    bencher.iter(|| rust_b8d1ef0325cb0b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8D1EF0325CB0B4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8d1ef0325cb0b4a(regime);
                    bencher.iter(|| reference_b8d1ef0325cb0b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF201A2E6A004E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf201a2e6a004e3a(regime);
                    bencher.iter(|| rust_cf201a2e6a004e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF201A2E6A004E3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf201a2e6a004e3a(regime);
                    bencher.iter(|| reference_cf201a2e6a004e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0EBA6F912F0464F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0eba6f912f0464f(regime);
                    bencher.iter(|| rust_e0eba6f912f0464f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0EBA6F912F0464F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0eba6f912f0464f(regime);
                    bencher.iter(|| reference_e0eba6f912f0464f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D01E07B497F174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d01e07b497f174(regime);
                    bencher.iter(|| rust_07d01e07b497f174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D01E07B497F174.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d01e07b497f174(regime);
                    bencher.iter(|| reference_07d01e07b497f174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F9D89616C78C7B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f9d89616c78c7b5(regime);
                    bencher.iter(|| rust_0f9d89616c78c7b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F9D89616C78C7B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f9d89616c78c7b5(regime);
                    bencher.iter(|| reference_0f9d89616c78c7b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1150BF87A360F05B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1150bf87a360f05b(regime);
                    bencher.iter(|| rust_1150bf87a360f05b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1150BF87A360F05B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1150bf87a360f05b(regime);
                    bencher.iter(|| reference_1150bf87a360f05b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77CF049671A6007E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77cf049671a6007e(regime);
                    bencher.iter(|| rust_77cf049671a6007e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77CF049671A6007E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77cf049671a6007e(regime);
                    bencher.iter(|| reference_77cf049671a6007e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF64134C86024A01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af64134c86024a01(regime);
                    bencher.iter(|| rust_af64134c86024a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF64134C86024A01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af64134c86024a01(regime);
                    bencher.iter(|| reference_af64134c86024a01(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3891200D517F6718 , REFERENCE_3891200D517F6718 , RUST_38BC529703CD5F34 , REFERENCE_38BC529703CD5F34 , RUST_40DAE8B7484B641E , REFERENCE_40DAE8B7484B641E , RUST_4BC78BF05C10C4CD , REFERENCE_4BC78BF05C10C4CD , RUST_4FB14987F83E5FEB , REFERENCE_4FB14987F83E5FEB , RUST_52C4B44BD4F9A72D , REFERENCE_52C4B44BD4F9A72D , RUST_5DF27B8E1DDD1B39 , REFERENCE_5DF27B8E1DDD1B39 , RUST_6A29A8D89301464E , REFERENCE_6A29A8D89301464E , RUST_6EC19D808D75ACC1 , REFERENCE_6EC19D808D75ACC1 , RUST_783DDD4A36D1FA77 , REFERENCE_783DDD4A36D1FA77 , RUST_852273D70091F757 , REFERENCE_852273D70091F757 , RUST_8FFCCDC3A3CF1606 , REFERENCE_8FFCCDC3A3CF1606 , RUST_A17695EBFC4D4E61 , REFERENCE_A17695EBFC4D4E61 , RUST_B408D5E5BF00B313 , REFERENCE_B408D5E5BF00B313 , RUST_C2D5361A12807BCA , REFERENCE_C2D5361A12807BCA , RUST_DD2B165664293F1D , REFERENCE_DD2B165664293F1D , RUST_E0844EFC9E5EE35D , REFERENCE_E0844EFC9E5EE35D , RUST_E8934D45816A00C6 , REFERENCE_E8934D45816A00C6 , RUST_F71B67E2197701DA , REFERENCE_F71B67E2197701DA , RUST_924895F02580E5C7 , REFERENCE_924895F02580E5C7 , RUST_C118B2CC0DF0E9C5 , REFERENCE_C118B2CC0DF0E9C5 , RUST_0F1754AC6005084A , REFERENCE_0F1754AC6005084A , RUST_26560AB18DE13382 , REFERENCE_26560AB18DE13382 , RUST_38BF6537DF4F8B86 , REFERENCE_38BF6537DF4F8B86 , RUST_B8D1EF0325CB0B4A , REFERENCE_B8D1EF0325CB0B4A , RUST_CF201A2E6A004E3A , REFERENCE_CF201A2E6A004E3A , RUST_E0EBA6F912F0464F , REFERENCE_E0EBA6F912F0464F , RUST_07D01E07B497F174 , REFERENCE_07D01E07B497F174 , RUST_0F9D89616C78C7B5 , REFERENCE_0F9D89616C78C7B5 , RUST_1150BF87A360F05B , REFERENCE_1150BF87A360F05B , RUST_77CF049671A6007E , REFERENCE_77CF049671A6007E , RUST_AF64134C86024A01 , REFERENCE_AF64134C86024A01] , } , } ,);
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
