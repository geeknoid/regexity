//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_006";
regexity::regex!(Native0, "'(\\d+)m'", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "'(\\d+)m'", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "'(\\S+)'", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "'(\\S+)'", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "%\\{\\+([^}]+)\\}", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "%\\{\\+([^}]+)\\}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\[\\[([^\\]]+)\\]\\]", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\[\\[([^\\]]+)\\]\\]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "to_string!\\(([^)]+)\\)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "to_string!\\(([^)]+)\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\[IO\\.File\\]::Delete\\('([^']+)'\\)",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\[IO\\.File\\]::Delete\\('([^']+)'\\)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\"(\\w+)\\\":", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\"(\\w+)\\\":", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "azure-storage-account-(.+)-secret", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "azure-storage-account-(.+)-secret", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue '([^']+)'",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue '([^']+)'",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\(([^)]+)\\)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\(([^)]+)\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "ReadAllBytes\\('([^']+)'\\)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "ReadAllBytes\\('([^']+)'\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\.\\.\\.(\\d+) lines hidden\\.\\.\\.",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\.\\.\\.(\\d+) lines hidden\\.\\.\\.",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "for (\\w+)\\.Next\\(\\)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "for (\\w+)\\.Next\\(\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "-- migrations hash: ([^\\n]+)\\n", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "-- migrations hash: ([^\\n]+)\\n", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "unknown field \"([^\"]+)\"", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "unknown field \"([^\"]+)\"", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<chatusr>([^<]+)</chatusr>", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<chatusr>([^<]+)</chatusr>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "'([^']+)'", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "'([^']+)'", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "args\\[(.+)]", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "args\\[(.+)]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "> (\\d+) \\|", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "> (\\d+) \\|", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "// All (\\d+) active analyzers:", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "// All (\\d+) active analyzers:", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.layers\\.(\\d+)\\.", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.layers\\.(\\d+)\\.", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "validating ([^:]+):", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "validating ([^:]+):", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "spec\\.devices\\[(\\d+)\\]\\.basic\\.",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "spec\\.devices\\[(\\d+)\\]\\.basic\\.",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Remove-Item -Force -ErrorAction SilentlyContinue '([^']+)'",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Remove-Item -Force -ErrorAction SilentlyContinue '([^']+)'",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, " R(\\d+) ", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, " R(\\d+) ", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\[IO\\.File\\]::Replace\\(\\$tmp,'([^']+)',",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\[IO\\.File\\]::Replace\\(\\$tmp,'([^']+)',",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "/vod/detail/id/(\\d+)\\.html", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "/vod/detail/id/(\\d+)\\.html", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "LINTER_FLAGS=\"([^\"]+)\"", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "LINTER_FLAGS=\"([^\"]+)\"", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\"([^\"]+)\"", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\"([^\"]+)\"", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "-Node '([^']+)'", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "-Node '([^']+)'", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "q_(\\d+)_vec", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "q_(\\d+)_vec", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\[IO\\.File\\]::Move\\(\\$tmp,'([^']+)'\\)",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\[IO\\.File\\]::Move\\(\\$tmp,'([^']+)'\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15740usize,
        id: "30b8c1450d35cc12",
        pattern: "'(\\d+)m'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/tsdb/graphite/query.go#L328",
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
        index: 16445usize,
        id: "316b7695bb26c64c",
        pattern: "'(\\S+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aiven/aiven-operator/blob/7aaa656c3f34dd2c7caa627a0ead1882cfcaaa5d/generators/docs/generator.go#L238",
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
        index: 16423usize,
        id: "35bedb8c357d8534",
        pattern: "%\\{\\+([^}]+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/flashcatcloud/categraf/blob/8737a8d78454bad2317a30b1dbcad1f5caa32f05/logs/util/date_format.go#L14",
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
        index: 16421usize,
        id: "3d546c004b7cd9cc",
        pattern: "\\[\\[([^\\]]+)\\]\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tencent/WeKnora/blob/84a35993d29c1d6f39ec7ef0b2455adf025d20c7/internal/application/service/wiki_page.go#L23",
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
        index: 16114usize,
        id: "46304229e22aea0d",
        pattern: "to_string!\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/cluster-logging-operator/blob/edd266bec902f97c34fbc22172e724c3fdee9ee5/internal/generator/vector/output/common/template/template.go#L19",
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
        index: 16517usize,
        id: "4ab1d2a932f94f8c",
        pattern: "\\[IO\\.File\\]::Delete\\('([^']+)'\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L121",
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
        index: 6230usize,
        id: "4fbc5d28f56076d8",
        pattern: "\\\"(\\w+)\\\":",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/lowercase_camel_json.go",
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
        index: 13097usize,
        id: "507a9a8e9edaaf9e",
        pattern: "azure-storage-account-(.+)-secret",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/csi-translation-lib/plugins/azure_file.go",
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
        index: 16513usize,
        id: "64007227521cca3e",
        pattern: "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue '([^']+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L117",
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
        index: 16225usize,
        id: "66bf1b5f8682de5b",
        pattern: "\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L306",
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
        index: 16510usize,
        id: "66f52c2c3cad7af1",
        pattern: "ReadAllBytes\\('([^']+)'\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L114",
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
        index: 16355usize,
        id: "71283d00d1618af4",
        pattern: "\\.\\.\\.(\\d+) lines hidden\\.\\.\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dagger/dagger/blob/106d6283992b470d157c88e7667d88a9fbd01000/dagql/idtui/frontend_pretty_test.go#L414",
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
        index: 16166usize,
        id: "72f12f00291636e1",
        pattern: "for (\\w+)\\.Next\\(\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/Momento/blob/201c1eaca1c096432638c9de5a36990437562402/internal/httpapi/row_error_guard_test.go#L33",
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
        index: 3319usize,
        id: "7c39c74229a24bea",
        pattern: "-- migrations hash: ([^\\n]+)\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/dbal/testhelpers.go",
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
        index: 16527usize,
        id: "7eaddf57867765e9",
        pattern: "unknown field \"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/usememos/memos/blob/0e9e94e0e8758052ae8ee6cab4510a8266f1e32f/store/deployment_config.go#L34",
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
        index: 16009usize,
        id: "82be3cf9d36598ca",
        pattern: "<chatusr>([^<]+)</chatusr>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L3555",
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
        index: 472usize,
        id: "90d7803dfb3cadf0",
        pattern: "'([^']+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/nuget/nuget.go",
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
        index: 13079usize,
        id: "9b127d0e96b2dc76",
        pattern: "args\\[(.+)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/caddyfile/importargs.go",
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
        index: 4507usize,
        id: "a4d4d953bbc89857",
        pattern: "> (\\d+) \\|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/cssjs/inline_imports.go",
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
        index: 15952usize,
        id: "a60166a398e04dbd",
        pattern: "// All (\\d+) active analyzers:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/github/gh-aw/blob/99923727a1aedcab02b5862f5984670054ac04a7/pkg/linters/doc_sync_test.go#L50",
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
        index: 15671usize,
        id: "a858872e4189e4f7",
        pattern: "\\.layers\\.(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/x/create/quantpolicy.go#L21",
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
        index: 16146usize,
        id: "a9bfe8677a84872a",
        pattern: "validating ([^:]+):",
        engine: "Go regexp (RE2)",
        url: "https://github.com/talentohq/talento-cli/blob/abefefa4988bbcba1cb67e7cb288c0c7e5c6b1b4/internal/schema/validation.go#L25",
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
        index: 13752usize,
        id: "b84ecaa692f2a965",
        pattern: "spec\\.devices\\[(\\d+)\\]\\.basic\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/resource/validation/validation.go",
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
        index: 16514usize,
        id: "cc880ac4c28bd5c4",
        pattern: "Remove-Item -Force -ErrorAction SilentlyContinue '([^']+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L118",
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
        index: 15620usize,
        id: "d1225a1e41e6ab9b",
        pattern: " R(\\d+) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/discover/gpu.go#L48",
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
        index: 16519usize,
        id: "d579b410712378fb",
        pattern: "\\[IO\\.File\\]::Replace\\(\\$tmp,'([^']+)',",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L123",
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
        index: 15892usize,
        id: "d7d2db393d551487",
        pattern: "/vod/detail/id/(\\d+)\\.html",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/shandian/shandian.go#L21",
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
        index: 15951usize,
        id: "da67dd852e88e52a",
        pattern: "LINTER_FLAGS=\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/github/gh-aw/blob/99923727a1aedcab02b5862f5984670054ac04a7/pkg/linters/doc_sync_test.go#L22",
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
        index: 15785usize,
        id: "e0d2fb1c124c76fb",
        pattern: "\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nakagami/firebirdsql/blob/525d187b86865f0d07548c26c7e71131802c134e/_attic/timezonemap/main.go#L56",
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
        index: 16522usize,
        id: "eabe0d72ebc1fdbf",
        pattern: "-Node '([^']+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L395",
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
        index: 16584usize,
        id: "ebcd633860ae8746",
        pattern: "q_(\\d+)_vec",
        engine: "Go regexp (RE2)",
        url: "https://github.com/qidaoyigeren/cs-interview-flow/blob/add8efc638f3a19a2bfbabec32f51c3449d9b622/internal/engine/infinity/chunk.go#L291",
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
        index: 16512usize,
        id: "ef0856f7c16e534b",
        pattern: "\\[IO\\.File\\]::Move\\(\\$tmp,'([^']+)'\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L116",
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
    fn setup_rust_30b8c1450d35cc12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_30B8C1450D35CC12, GROUP_NAME, "count_rust_d_m_30b8c1450d35cc12")]
    #[bench::empty(args = (0usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30b8c1450d35cc12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30b8c1450d35cc12)]
    fn rust_30b8c1450d35cc12(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30b8c1450d35cc12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30b8c1450d35cc12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30B8C1450D35CC12,
        GROUP_NAME,
        "count_rust_d_m_30b8c1450d35cc12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30b8c1450d35cc12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30b8c1450d35cc12)]
    fn reference_30b8c1450d35cc12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30b8c1450d35cc12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_316b7695bb26c64c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_316B7695BB26C64C, GROUP_NAME, "count_rust_s_316b7695bb26c64c")]
    #[bench::empty(args = (0usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_316b7695bb26c64c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_316b7695bb26c64c)]
    fn rust_316b7695bb26c64c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_316b7695bb26c64c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_316b7695bb26c64c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_316B7695BB26C64C,
        GROUP_NAME,
        "count_rust_s_316b7695bb26c64c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_316b7695bb26c64c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_316b7695bb26c64c)]
    fn reference_316b7695bb26c64c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_316b7695bb26c64c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35bedb8c357d8534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35BEDB8C357D8534,
        GROUP_NAME,
        "count_rust_pattern_35bedb8c357d8534"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35bedb8c357d8534)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35bedb8c357d8534)]
    fn rust_35bedb8c357d8534(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35bedb8c357d8534"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35bedb8c357d8534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35BEDB8C357D8534,
        GROUP_NAME,
        "count_rust_pattern_35bedb8c357d8534"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35bedb8c357d8534)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35bedb8c357d8534)]
    fn reference_35bedb8c357d8534(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35bedb8c357d8534"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d546c004b7cd9cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D546C004B7CD9CC,
        GROUP_NAME,
        "count_rust_pattern_3d546c004b7cd9cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d546c004b7cd9cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d546c004b7cd9cc)]
    fn rust_3d546c004b7cd9cc(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d546c004b7cd9cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d546c004b7cd9cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D546C004B7CD9CC,
        GROUP_NAME,
        "count_rust_pattern_3d546c004b7cd9cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d546c004b7cd9cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d546c004b7cd9cc)]
    fn reference_3d546c004b7cd9cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d546c004b7cd9cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46304229e22aea0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46304229E22AEA0D,
        GROUP_NAME,
        "count_rust_to_string_46304229e22aea0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46304229e22aea0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46304229e22aea0d)]
    fn rust_46304229e22aea0d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46304229e22aea0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46304229e22aea0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46304229E22AEA0D,
        GROUP_NAME,
        "count_rust_to_string_46304229e22aea0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46304229e22aea0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46304229e22aea0d)]
    fn reference_46304229e22aea0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46304229e22aea0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ab1d2a932f94f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AB1D2A932F94F8C,
        GROUP_NAME,
        "count_rust_io_file_delete_4ab1d2a932f94f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ab1d2a932f94f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ab1d2a932f94f8c)]
    fn rust_4ab1d2a932f94f8c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ab1d2a932f94f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ab1d2a932f94f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AB1D2A932F94F8C,
        GROUP_NAME,
        "count_rust_io_file_delete_4ab1d2a932f94f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ab1d2a932f94f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ab1d2a932f94f8c)]
    fn reference_4ab1d2a932f94f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ab1d2a932f94f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fbc5d28f56076d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4FBC5D28F56076D8, GROUP_NAME, "count_rust_w_4fbc5d28f56076d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fbc5d28f56076d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fbc5d28f56076d8)]
    fn rust_4fbc5d28f56076d8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fbc5d28f56076d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fbc5d28f56076d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FBC5D28F56076D8,
        GROUP_NAME,
        "count_rust_w_4fbc5d28f56076d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fbc5d28f56076d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fbc5d28f56076d8)]
    fn reference_4fbc5d28f56076d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fbc5d28f56076d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_507a9a8e9edaaf9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_507A9A8E9EDAAF9E,
        GROUP_NAME,
        "count_rust_azure_storage_account_secret_507a9a8e9edaaf9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_507a9a8e9edaaf9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_507a9a8e9edaaf9e)]
    fn rust_507a9a8e9edaaf9e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_507a9a8e9edaaf9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_507a9a8e9edaaf9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_507A9A8E9EDAAF9E,
        GROUP_NAME,
        "count_rust_azure_storage_account_secret_507a9a8e9edaaf9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_507a9a8e9edaaf9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_507a9a8e9edaaf9e)]
    fn reference_507a9a8e9edaaf9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_507a9a8e9edaaf9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64007227521cca3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64007227521CCA3E,
        GROUP_NAME,
        "count_rust_remove_item_recurse_force_64007227521cca3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64007227521cca3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64007227521cca3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64007227521cca3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64007227521cca3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64007227521cca3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64007227521cca3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64007227521cca3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64007227521cca3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64007227521cca3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64007227521cca3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64007227521cca3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64007227521cca3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64007227521cca3e)]
    fn rust_64007227521cca3e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64007227521cca3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64007227521cca3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64007227521CCA3E,
        GROUP_NAME,
        "count_rust_remove_item_recurse_force_64007227521cca3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64007227521cca3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64007227521cca3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64007227521cca3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64007227521cca3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64007227521cca3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64007227521cca3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64007227521cca3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64007227521cca3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64007227521cca3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64007227521cca3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64007227521cca3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64007227521cca3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64007227521cca3e)]
    fn reference_64007227521cca3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64007227521cca3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66bf1b5f8682de5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66BF1B5F8682DE5B,
        GROUP_NAME,
        "count_rust_pattern_66bf1b5f8682de5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66bf1b5f8682de5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66bf1b5f8682de5b)]
    fn rust_66bf1b5f8682de5b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66bf1b5f8682de5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66bf1b5f8682de5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66BF1B5F8682DE5B,
        GROUP_NAME,
        "count_rust_pattern_66bf1b5f8682de5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66bf1b5f8682de5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66bf1b5f8682de5b)]
    fn reference_66bf1b5f8682de5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66bf1b5f8682de5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66f52c2c3cad7af1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66F52C2C3CAD7AF1,
        GROUP_NAME,
        "count_rust_readallbytes_66f52c2c3cad7af1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66f52c2c3cad7af1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66f52c2c3cad7af1)]
    fn rust_66f52c2c3cad7af1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66f52c2c3cad7af1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66f52c2c3cad7af1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66F52C2C3CAD7AF1,
        GROUP_NAME,
        "count_rust_readallbytes_66f52c2c3cad7af1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66f52c2c3cad7af1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66f52c2c3cad7af1)]
    fn reference_66f52c2c3cad7af1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66f52c2c3cad7af1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71283d00d1618af4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71283D00D1618AF4,
        GROUP_NAME,
        "count_rust_d_lines_hidden_71283d00d1618af4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71283d00d1618af4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71283d00d1618af4)]
    fn rust_71283d00d1618af4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71283d00d1618af4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71283d00d1618af4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71283D00D1618AF4,
        GROUP_NAME,
        "count_rust_d_lines_hidden_71283d00d1618af4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71283d00d1618af4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71283d00d1618af4)]
    fn reference_71283d00d1618af4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71283d00d1618af4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72f12f00291636e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72F12F00291636E1,
        GROUP_NAME,
        "count_rust_for_w_next_72f12f00291636e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72f12f00291636e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72f12f00291636e1)]
    fn rust_72f12f00291636e1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72f12f00291636e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72f12f00291636e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72F12F00291636E1,
        GROUP_NAME,
        "count_rust_for_w_next_72f12f00291636e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72f12f00291636e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72f12f00291636e1)]
    fn reference_72f12f00291636e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72f12f00291636e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c39c74229a24bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C39C74229A24BEA,
        GROUP_NAME,
        "count_rust_migrations_hash_n_n_7c39c74229a24bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c39c74229a24bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c39c74229a24bea)]
    fn rust_7c39c74229a24bea(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c39c74229a24bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c39c74229a24bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C39C74229A24BEA,
        GROUP_NAME,
        "count_rust_migrations_hash_n_n_7c39c74229a24bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c39c74229a24bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c39c74229a24bea)]
    fn reference_7c39c74229a24bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c39c74229a24bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eaddf57867765e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EADDF57867765E9,
        GROUP_NAME,
        "count_rust_unknown_field_7eaddf57867765e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eaddf57867765e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eaddf57867765e9)]
    fn rust_7eaddf57867765e9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eaddf57867765e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eaddf57867765e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EADDF57867765E9,
        GROUP_NAME,
        "count_rust_unknown_field_7eaddf57867765e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eaddf57867765e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eaddf57867765e9)]
    fn reference_7eaddf57867765e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eaddf57867765e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82be3cf9d36598ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82BE3CF9D36598CA,
        GROUP_NAME,
        "count_rust_chatusr_chatusr_82be3cf9d36598ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82be3cf9d36598ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82be3cf9d36598ca)]
    fn rust_82be3cf9d36598ca(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82be3cf9d36598ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82be3cf9d36598ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82BE3CF9D36598CA,
        GROUP_NAME,
        "count_rust_chatusr_chatusr_82be3cf9d36598ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82be3cf9d36598ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82be3cf9d36598ca)]
    fn reference_82be3cf9d36598ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82be3cf9d36598ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90d7803dfb3cadf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90D7803DFB3CADF0,
        GROUP_NAME,
        "count_rust_pattern_90d7803dfb3cadf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90d7803dfb3cadf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90d7803dfb3cadf0)]
    fn rust_90d7803dfb3cadf0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90d7803dfb3cadf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90d7803dfb3cadf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90D7803DFB3CADF0,
        GROUP_NAME,
        "count_rust_pattern_90d7803dfb3cadf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90d7803dfb3cadf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90d7803dfb3cadf0)]
    fn reference_90d7803dfb3cadf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90d7803dfb3cadf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b127d0e96b2dc76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B127D0E96B2DC76, GROUP_NAME, "count_rust_args_9b127d0e96b2dc76")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b127d0e96b2dc76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b127d0e96b2dc76)]
    fn rust_9b127d0e96b2dc76(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b127d0e96b2dc76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b127d0e96b2dc76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B127D0E96B2DC76,
        GROUP_NAME,
        "count_rust_args_9b127d0e96b2dc76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b127d0e96b2dc76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b127d0e96b2dc76)]
    fn reference_9b127d0e96b2dc76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b127d0e96b2dc76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4d4d953bbc89857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A4D4D953BBC89857, GROUP_NAME, "count_rust_d_a4d4d953bbc89857")]
    #[bench::empty(args = (0usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4d4d953bbc89857)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4d4d953bbc89857)]
    fn rust_a4d4d953bbc89857(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4d4d953bbc89857"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4d4d953bbc89857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4D4D953BBC89857,
        GROUP_NAME,
        "count_rust_d_a4d4d953bbc89857"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4d4d953bbc89857)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4d4d953bbc89857)]
    fn reference_a4d4d953bbc89857(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4d4d953bbc89857"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a60166a398e04dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A60166A398E04DBD,
        GROUP_NAME,
        "count_rust_all_d_active_analyzers_a60166a398e04dbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a60166a398e04dbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a60166a398e04dbd)]
    fn rust_a60166a398e04dbd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a60166a398e04dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a60166a398e04dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A60166A398E04DBD,
        GROUP_NAME,
        "count_rust_all_d_active_analyzers_a60166a398e04dbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a60166a398e04dbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a60166a398e04dbd)]
    fn reference_a60166a398e04dbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a60166a398e04dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a858872e4189e4f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A858872E4189E4F7,
        GROUP_NAME,
        "count_rust_layers_d_a858872e4189e4f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a858872e4189e4f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a858872e4189e4f7)]
    fn rust_a858872e4189e4f7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a858872e4189e4f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a858872e4189e4f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A858872E4189E4F7,
        GROUP_NAME,
        "count_rust_layers_d_a858872e4189e4f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a858872e4189e4f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a858872e4189e4f7)]
    fn reference_a858872e4189e4f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a858872e4189e4f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9bfe8677a84872a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9BFE8677A84872A,
        GROUP_NAME,
        "count_rust_validating_a9bfe8677a84872a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9bfe8677a84872a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9bfe8677a84872a)]
    fn rust_a9bfe8677a84872a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9bfe8677a84872a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9bfe8677a84872a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9BFE8677A84872A,
        GROUP_NAME,
        "count_rust_validating_a9bfe8677a84872a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9bfe8677a84872a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9bfe8677a84872a)]
    fn reference_a9bfe8677a84872a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9bfe8677a84872a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b84ecaa692f2a965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B84ECAA692F2A965,
        GROUP_NAME,
        "count_rust_spec_devices_d_basic_b84ecaa692f2a965"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b84ecaa692f2a965)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b84ecaa692f2a965)]
    fn rust_b84ecaa692f2a965(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b84ecaa692f2a965"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b84ecaa692f2a965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B84ECAA692F2A965,
        GROUP_NAME,
        "count_rust_spec_devices_d_basic_b84ecaa692f2a965"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b84ecaa692f2a965)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b84ecaa692f2a965)]
    fn reference_b84ecaa692f2a965(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b84ecaa692f2a965"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc880ac4c28bd5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC880AC4C28BD5C4,
        GROUP_NAME,
        "count_rust_remove_item_force_erroractio_cc880ac4c28bd5c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc880ac4c28bd5c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc880ac4c28bd5c4)]
    fn rust_cc880ac4c28bd5c4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc880ac4c28bd5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc880ac4c28bd5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC880AC4C28BD5C4,
        GROUP_NAME,
        "count_rust_remove_item_force_erroractio_cc880ac4c28bd5c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc880ac4c28bd5c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc880ac4c28bd5c4)]
    fn reference_cc880ac4c28bd5c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc880ac4c28bd5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1225a1e41e6ab9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D1225A1E41E6AB9B, GROUP_NAME, "count_rust_r_d_d1225a1e41e6ab9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1225a1e41e6ab9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1225a1e41e6ab9b)]
    fn rust_d1225a1e41e6ab9b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1225a1e41e6ab9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1225a1e41e6ab9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1225A1E41E6AB9B,
        GROUP_NAME,
        "count_rust_r_d_d1225a1e41e6ab9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1225a1e41e6ab9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1225a1e41e6ab9b)]
    fn reference_d1225a1e41e6ab9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1225a1e41e6ab9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d579b410712378fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D579B410712378FB,
        GROUP_NAME,
        "count_rust_io_file_replace_tmp_d579b410712378fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d579b410712378fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d579b410712378fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d579b410712378fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d579b410712378fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d579b410712378fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d579b410712378fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d579b410712378fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d579b410712378fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d579b410712378fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d579b410712378fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d579b410712378fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d579b410712378fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d579b410712378fb)]
    fn rust_d579b410712378fb(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d579b410712378fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d579b410712378fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D579B410712378FB,
        GROUP_NAME,
        "count_rust_io_file_replace_tmp_d579b410712378fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d579b410712378fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d579b410712378fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d579b410712378fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d579b410712378fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d579b410712378fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d579b410712378fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d579b410712378fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d579b410712378fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d579b410712378fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d579b410712378fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d579b410712378fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d579b410712378fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d579b410712378fb)]
    fn reference_d579b410712378fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d579b410712378fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7d2db393d551487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7D2DB393D551487,
        GROUP_NAME,
        "count_rust_vod_detail_id_d_d7d2db393d551487"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7d2db393d551487)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7d2db393d551487)]
    fn rust_d7d2db393d551487(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7d2db393d551487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7d2db393d551487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7D2DB393D551487,
        GROUP_NAME,
        "count_rust_vod_detail_id_d_d7d2db393d551487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7d2db393d551487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7d2db393d551487)]
    fn reference_d7d2db393d551487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7d2db393d551487"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da67dd852e88e52a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA67DD852E88E52A,
        GROUP_NAME,
        "count_rust_linter_flags_da67dd852e88e52a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da67dd852e88e52a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da67dd852e88e52a)]
    fn rust_da67dd852e88e52a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da67dd852e88e52a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da67dd852e88e52a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA67DD852E88E52A,
        GROUP_NAME,
        "count_rust_linter_flags_da67dd852e88e52a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da67dd852e88e52a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da67dd852e88e52a)]
    fn reference_da67dd852e88e52a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da67dd852e88e52a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0d2fb1c124c76fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0D2FB1C124C76FB,
        GROUP_NAME,
        "count_rust_pattern_e0d2fb1c124c76fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0d2fb1c124c76fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0d2fb1c124c76fb)]
    fn rust_e0d2fb1c124c76fb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0d2fb1c124c76fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0d2fb1c124c76fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0D2FB1C124C76FB,
        GROUP_NAME,
        "count_rust_pattern_e0d2fb1c124c76fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0d2fb1c124c76fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0d2fb1c124c76fb)]
    fn reference_e0d2fb1c124c76fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0d2fb1c124c76fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eabe0d72ebc1fdbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EABE0D72EBC1FDBF, GROUP_NAME, "count_rust_node_eabe0d72ebc1fdbf")]
    #[bench::empty(args = (0usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eabe0d72ebc1fdbf)]
    fn rust_eabe0d72ebc1fdbf(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eabe0d72ebc1fdbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eabe0d72ebc1fdbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EABE0D72EBC1FDBF,
        GROUP_NAME,
        "count_rust_node_eabe0d72ebc1fdbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eabe0d72ebc1fdbf)]
    fn reference_eabe0d72ebc1fdbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eabe0d72ebc1fdbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebcd633860ae8746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBCD633860AE8746,
        GROUP_NAME,
        "count_rust_q_d_vec_ebcd633860ae8746"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebcd633860ae8746)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebcd633860ae8746)]
    fn rust_ebcd633860ae8746(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebcd633860ae8746"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebcd633860ae8746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBCD633860AE8746,
        GROUP_NAME,
        "count_rust_q_d_vec_ebcd633860ae8746"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebcd633860ae8746)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebcd633860ae8746)]
    fn reference_ebcd633860ae8746(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebcd633860ae8746"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef0856f7c16e534b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF0856F7C16E534B,
        GROUP_NAME,
        "count_rust_io_file_move_tmp_ef0856f7c16e534b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef0856f7c16e534b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef0856f7c16e534b)]
    fn rust_ef0856f7c16e534b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef0856f7c16e534b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef0856f7c16e534b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF0856F7C16E534B,
        GROUP_NAME,
        "count_rust_io_file_move_tmp_ef0856f7c16e534b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef0856f7c16e534b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef0856f7c16e534b)]
    fn reference_ef0856f7c16e534b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef0856f7c16e534b"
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
                criterion::BenchmarkId::new(RUST_30B8C1450D35CC12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30b8c1450d35cc12(regime);
                    bencher.iter(|| rust_30b8c1450d35cc12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30B8C1450D35CC12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30b8c1450d35cc12(regime);
                    bencher.iter(|| reference_30b8c1450d35cc12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_316B7695BB26C64C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_316b7695bb26c64c(regime);
                    bencher.iter(|| rust_316b7695bb26c64c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_316B7695BB26C64C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_316b7695bb26c64c(regime);
                    bencher.iter(|| reference_316b7695bb26c64c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35BEDB8C357D8534.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35bedb8c357d8534(regime);
                    bencher.iter(|| rust_35bedb8c357d8534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35BEDB8C357D8534.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35bedb8c357d8534(regime);
                    bencher.iter(|| reference_35bedb8c357d8534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D546C004B7CD9CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d546c004b7cd9cc(regime);
                    bencher.iter(|| rust_3d546c004b7cd9cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D546C004B7CD9CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d546c004b7cd9cc(regime);
                    bencher.iter(|| reference_3d546c004b7cd9cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46304229E22AEA0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46304229e22aea0d(regime);
                    bencher.iter(|| rust_46304229e22aea0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46304229E22AEA0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46304229e22aea0d(regime);
                    bencher.iter(|| reference_46304229e22aea0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AB1D2A932F94F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ab1d2a932f94f8c(regime);
                    bencher.iter(|| rust_4ab1d2a932f94f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AB1D2A932F94F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ab1d2a932f94f8c(regime);
                    bencher.iter(|| reference_4ab1d2a932f94f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FBC5D28F56076D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fbc5d28f56076d8(regime);
                    bencher.iter(|| rust_4fbc5d28f56076d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FBC5D28F56076D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fbc5d28f56076d8(regime);
                    bencher.iter(|| reference_4fbc5d28f56076d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_507A9A8E9EDAAF9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_507a9a8e9edaaf9e(regime);
                    bencher.iter(|| rust_507a9a8e9edaaf9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_507A9A8E9EDAAF9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_507a9a8e9edaaf9e(regime);
                    bencher.iter(|| reference_507a9a8e9edaaf9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64007227521CCA3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64007227521cca3e(regime);
                    bencher.iter(|| rust_64007227521cca3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64007227521CCA3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64007227521cca3e(regime);
                    bencher.iter(|| reference_64007227521cca3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66BF1B5F8682DE5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66bf1b5f8682de5b(regime);
                    bencher.iter(|| rust_66bf1b5f8682de5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66BF1B5F8682DE5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66bf1b5f8682de5b(regime);
                    bencher.iter(|| reference_66bf1b5f8682de5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66F52C2C3CAD7AF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66f52c2c3cad7af1(regime);
                    bencher.iter(|| rust_66f52c2c3cad7af1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66F52C2C3CAD7AF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66f52c2c3cad7af1(regime);
                    bencher.iter(|| reference_66f52c2c3cad7af1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71283D00D1618AF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71283d00d1618af4(regime);
                    bencher.iter(|| rust_71283d00d1618af4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71283D00D1618AF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71283d00d1618af4(regime);
                    bencher.iter(|| reference_71283d00d1618af4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72F12F00291636E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72f12f00291636e1(regime);
                    bencher.iter(|| rust_72f12f00291636e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72F12F00291636E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72f12f00291636e1(regime);
                    bencher.iter(|| reference_72f12f00291636e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C39C74229A24BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c39c74229a24bea(regime);
                    bencher.iter(|| rust_7c39c74229a24bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C39C74229A24BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c39c74229a24bea(regime);
                    bencher.iter(|| reference_7c39c74229a24bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EADDF57867765E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eaddf57867765e9(regime);
                    bencher.iter(|| rust_7eaddf57867765e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EADDF57867765E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eaddf57867765e9(regime);
                    bencher.iter(|| reference_7eaddf57867765e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82BE3CF9D36598CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82be3cf9d36598ca(regime);
                    bencher.iter(|| rust_82be3cf9d36598ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82BE3CF9D36598CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82be3cf9d36598ca(regime);
                    bencher.iter(|| reference_82be3cf9d36598ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90D7803DFB3CADF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90d7803dfb3cadf0(regime);
                    bencher.iter(|| rust_90d7803dfb3cadf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90D7803DFB3CADF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90d7803dfb3cadf0(regime);
                    bencher.iter(|| reference_90d7803dfb3cadf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B127D0E96B2DC76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b127d0e96b2dc76(regime);
                    bencher.iter(|| rust_9b127d0e96b2dc76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B127D0E96B2DC76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b127d0e96b2dc76(regime);
                    bencher.iter(|| reference_9b127d0e96b2dc76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4D4D953BBC89857.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4d4d953bbc89857(regime);
                    bencher.iter(|| rust_a4d4d953bbc89857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4D4D953BBC89857.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4d4d953bbc89857(regime);
                    bencher.iter(|| reference_a4d4d953bbc89857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A60166A398E04DBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a60166a398e04dbd(regime);
                    bencher.iter(|| rust_a60166a398e04dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A60166A398E04DBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a60166a398e04dbd(regime);
                    bencher.iter(|| reference_a60166a398e04dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A858872E4189E4F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a858872e4189e4f7(regime);
                    bencher.iter(|| rust_a858872e4189e4f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A858872E4189E4F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a858872e4189e4f7(regime);
                    bencher.iter(|| reference_a858872e4189e4f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9BFE8677A84872A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9bfe8677a84872a(regime);
                    bencher.iter(|| rust_a9bfe8677a84872a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9BFE8677A84872A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9bfe8677a84872a(regime);
                    bencher.iter(|| reference_a9bfe8677a84872a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B84ECAA692F2A965.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b84ecaa692f2a965(regime);
                    bencher.iter(|| rust_b84ecaa692f2a965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B84ECAA692F2A965.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b84ecaa692f2a965(regime);
                    bencher.iter(|| reference_b84ecaa692f2a965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC880AC4C28BD5C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc880ac4c28bd5c4(regime);
                    bencher.iter(|| rust_cc880ac4c28bd5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC880AC4C28BD5C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc880ac4c28bd5c4(regime);
                    bencher.iter(|| reference_cc880ac4c28bd5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1225A1E41E6AB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1225a1e41e6ab9b(regime);
                    bencher.iter(|| rust_d1225a1e41e6ab9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1225A1E41E6AB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1225a1e41e6ab9b(regime);
                    bencher.iter(|| reference_d1225a1e41e6ab9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D579B410712378FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d579b410712378fb(regime);
                    bencher.iter(|| rust_d579b410712378fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D579B410712378FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d579b410712378fb(regime);
                    bencher.iter(|| reference_d579b410712378fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7D2DB393D551487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7d2db393d551487(regime);
                    bencher.iter(|| rust_d7d2db393d551487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7D2DB393D551487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7d2db393d551487(regime);
                    bencher.iter(|| reference_d7d2db393d551487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA67DD852E88E52A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da67dd852e88e52a(regime);
                    bencher.iter(|| rust_da67dd852e88e52a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA67DD852E88E52A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da67dd852e88e52a(regime);
                    bencher.iter(|| reference_da67dd852e88e52a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0D2FB1C124C76FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0d2fb1c124c76fb(regime);
                    bencher.iter(|| rust_e0d2fb1c124c76fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0D2FB1C124C76FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0d2fb1c124c76fb(regime);
                    bencher.iter(|| reference_e0d2fb1c124c76fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EABE0D72EBC1FDBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eabe0d72ebc1fdbf(regime);
                    bencher.iter(|| rust_eabe0d72ebc1fdbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EABE0D72EBC1FDBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eabe0d72ebc1fdbf(regime);
                    bencher.iter(|| reference_eabe0d72ebc1fdbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBCD633860AE8746.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebcd633860ae8746(regime);
                    bencher.iter(|| rust_ebcd633860ae8746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBCD633860AE8746.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebcd633860ae8746(regime);
                    bencher.iter(|| reference_ebcd633860ae8746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF0856F7C16E534B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef0856f7c16e534b(regime);
                    bencher.iter(|| rust_ef0856f7c16e534b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF0856F7C16E534B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef0856f7c16e534b(regime);
                    bencher.iter(|| reference_ef0856f7c16e534b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_30B8C1450D35CC12 , REFERENCE_30B8C1450D35CC12 , RUST_316B7695BB26C64C , REFERENCE_316B7695BB26C64C , RUST_35BEDB8C357D8534 , REFERENCE_35BEDB8C357D8534 , RUST_3D546C004B7CD9CC , REFERENCE_3D546C004B7CD9CC , RUST_46304229E22AEA0D , REFERENCE_46304229E22AEA0D , RUST_4AB1D2A932F94F8C , REFERENCE_4AB1D2A932F94F8C , RUST_4FBC5D28F56076D8 , REFERENCE_4FBC5D28F56076D8 , RUST_507A9A8E9EDAAF9E , REFERENCE_507A9A8E9EDAAF9E , RUST_64007227521CCA3E , REFERENCE_64007227521CCA3E , RUST_66BF1B5F8682DE5B , REFERENCE_66BF1B5F8682DE5B , RUST_66F52C2C3CAD7AF1 , REFERENCE_66F52C2C3CAD7AF1 , RUST_71283D00D1618AF4 , REFERENCE_71283D00D1618AF4 , RUST_72F12F00291636E1 , REFERENCE_72F12F00291636E1 , RUST_7C39C74229A24BEA , REFERENCE_7C39C74229A24BEA , RUST_7EADDF57867765E9 , REFERENCE_7EADDF57867765E9 , RUST_82BE3CF9D36598CA , REFERENCE_82BE3CF9D36598CA , RUST_90D7803DFB3CADF0 , REFERENCE_90D7803DFB3CADF0 , RUST_9B127D0E96B2DC76 , REFERENCE_9B127D0E96B2DC76 , RUST_A4D4D953BBC89857 , REFERENCE_A4D4D953BBC89857 , RUST_A60166A398E04DBD , REFERENCE_A60166A398E04DBD , RUST_A858872E4189E4F7 , REFERENCE_A858872E4189E4F7 , RUST_A9BFE8677A84872A , REFERENCE_A9BFE8677A84872A , RUST_B84ECAA692F2A965 , REFERENCE_B84ECAA692F2A965 , RUST_CC880AC4C28BD5C4 , REFERENCE_CC880AC4C28BD5C4 , RUST_D1225A1E41E6AB9B , REFERENCE_D1225A1E41E6AB9B , RUST_D579B410712378FB , REFERENCE_D579B410712378FB , RUST_D7D2DB393D551487 , REFERENCE_D7D2DB393D551487 , RUST_DA67DD852E88E52A , REFERENCE_DA67DD852E88E52A , RUST_E0D2FB1C124C76FB , REFERENCE_E0D2FB1C124C76FB , RUST_EABE0D72EBC1FDBF , REFERENCE_EABE0D72EBC1FDBF , RUST_EBCD633860AE8746 , REFERENCE_EBCD633860AE8746 , RUST_EF0856F7C16E534B , REFERENCE_EF0856F7C16E534B] , } , } ,);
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
