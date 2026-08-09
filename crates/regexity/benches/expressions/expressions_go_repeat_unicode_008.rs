//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_008";
regexity::regex!(Native0, "\\{Emoji:\"([^\"]*)\"", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\{Emoji:\"([^\"]*)\"", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "entityId\\((.*)\\)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "entityId\\((.*)\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\('([^']*)',", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\('([^']*)',", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "id=\"leftRect\" fill=\"([^\"]*)\"", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "id=\"leftRect\" fill=\"([^\"]*)\"", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<D:href>([^<]*)</D:href>", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<D:href>([^<]*)</D:href>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\$cur -eq '([^']*)'", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\$cur -eq '([^']*)'", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "id=\"rightRect\" fill=\"([^\"]*)\"", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "id=\"rightRect\" fill=\"([^\"]*)\"", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "id=\"revisionRect\" fill=\"([^\"]*)\"",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "id=\"revisionRect\" fill=\"([^\"]*)\"",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "<([^\\s]*)>", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "<([^\\s]*)>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\|(?P<var>.*)\\|", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\|(?P<var>.*)\\|", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "FromBase64String\\('([^']*)'\\)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "FromBase64String\\('([^']*)'\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "--bundle\n([^\n]*)\n", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "--bundle\n([^\n]*)\n", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\"uid\":\"([\\w|-]*)\"", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\"uid\":\"([\\w|-]*)\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "messages\\.(.*)\\.json", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "messages\\.(.*)\\.json", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\(([^\\s]*)\\)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\(([^\\s]*)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)<(/?)script", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)<(/?)script", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "mali[-_]([a-z]\\d+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "mali[-_]([a-z]\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "adreno[-_](\\d+)", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "adreno[-_](\\d+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "-mod[ =](\\w+)", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "-mod[ =](\\w+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "os\\.getenv\\(['\"]([^'\"]+)['\"]\\)",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "os\\.getenv\\(['\"]([^'\"]+)['\"]\\)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)\"areaPhoneId\"\\s*:\\s*\"\\+([0-9]+)\"",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?i)\"areaPhoneId\"\\s*:\\s*\"\\+([0-9]+)\"",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?i)<title>(.*?)</title>", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?i)<title>(.*?)</title>", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)<meta\\s+name=['|\"]?generator['|\"]?",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?i)<meta\\s+name=['|\"]?generator['|\"]?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?i)<tr[^>]*>(.*?)</tr>", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?i)<tr[^>]*>(.*?)</tr>", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(?i)<t[dh][^>]*>(.*?)</t[dh]>", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(?i)<t[dh][^>]*>(.*?)</t[dh]>", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "--api-key[= ]\\S+", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "--api-key[= ]\\S+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?mi)\\r\\nUser-Agent: .+\\r\\n", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?mi)\\r\\nUser-Agent: .+\\r\\n", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "@\\{.+?:.+?}", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "@\\{.+?:.+?}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Embedding\\([a-z]+,(\\d+)\\)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Embedding\\([a-z]+,(\\d+)\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\[\\] 0x[0-9a-f]+ \\[runtime_test\\.TestDebugLogSym\\+0x[0-9a-f]+ .*/debuglog_test\\.go:[0-9]+\\]\\n",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\[\\] 0x[0-9a-f]+ \\[runtime_test\\.TestDebugLogSym\\+0x[0-9a-f]+ .*/debuglog_test\\.go:[0-9]+\\]\\n",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\|[a-zA-Z0-9_-]+=[^ \\t]+", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\|[a-zA-Z0-9_-]+=[^ \\t]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\[[0-9]+\\].*", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\[[0-9]+\\].*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8485usize,
        id: "4df95dc3178969c3",
        pattern: "\\{Emoji:\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/build/generate-emoji.go",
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
        index: 16468usize,
        id: "4f42f5a3d9571c2b",
        pattern: "entityId\\((.*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dynatrace-oss/terraform-provider-dynatrace/blob/6fcad34df7cdf74ee29cf4dcd1f39362d56b9d35/dynatrace/api/v1/config/customtags/service.go#L44",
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
        index: 16614usize,
        id: "4fd9d5dc505e1d65",
        pattern: "\\('([^']*)',",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pug-sh/pug/blob/6968d645272b272a38e8e691d3491f1ee7c536c7/internal/core/insights/rollup_test.go#L703",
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
        index: 13446usize,
        id: "58e1a07c9b612b9d",
        pattern: "id=\"leftRect\" fill=\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 16171usize,
        id: "662b2903ad40a4c7",
        pattern: "<D:href>([^<]*)</D:href>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kebZhang/Free5gc-TYcustom/blob/04b036ff997f812f2a9d98262dc9bfc97633533b/xnet/webdav/webdav_test.go#L245",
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
        index: 16518usize,
        id: "8b1a60edb15ac56c",
        pattern: "\\$cur -eq '([^']*)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L122",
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
        index: 13450usize,
        id: "8ef93fa2ec120a80",
        pattern: "id=\"rightRect\" fill=\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 13448usize,
        id: "a4f52cb4d6bcc5b5",
        pattern: "id=\"revisionRect\" fill=\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 4255usize,
        id: "ae72634c29bd24a1",
        pattern: "<([^\\s]*)>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/authors.go",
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
        index: 8544usize,
        id: "b344e176df266324",
        pattern: "\\|(?P<var>.*)\\|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/ruby/gemspec/parse.go",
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
        index: 16521usize,
        id: "b685da83962d27f6",
        pattern: "FromBase64String\\('([^']*)'\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L125",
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
        index: 16187usize,
        id: "b9e84bc6ba497ab2",
        pattern: "--bundle\n([^\n]*)\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/inspektor-gadget/inspektor-gadget/blob/69200806e821ce7f06302e97611c810c7d215b77/gadget-container/hooks/oci/main.go#L133",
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
        index: 15990usize,
        id: "cb15c1465e31f54a",
        pattern: "\"uid\":\"([\\w|-]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SohenDev/engramdb-visualization/blob/a0a2323b1f81118060e968c5104db797927d257b/pkg/tests/api/alerting/api_alertmanager_configuration_test.go#L122",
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
        index: 16153usize,
        id: "d355598af1fd8130",
        pattern: "messages\\.(.*)\\.json",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ld778585/myMqant/blob/3ecd0c108dc571f98359bd5a2f52a21fd03315e7/src/golang.org/x/text/message/pipeline/generate.go#L26",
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
        index: 6392usize,
        id: "ee6fbc1acefdb4bc",
        pattern: "\\(([^\\s]*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/authors.go",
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
        index: 1474usize,
        id: "01e3290a71ad167c",
        pattern: "(?i)<(/?)script",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/internal/go_templates/htmltemplate/js.go",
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
        index: 16117usize,
        id: "43dcdeb1941a2012",
        pattern: "mali[-_]([a-z]\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/komari-monitor/komari-agent/blob/8fdab5b336c122de539124166224977dc232b8c9/monitoring/unit/gpu_linux.go#L260",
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
        index: 16116usize,
        id: "382c890f62e01f02",
        pattern: "adreno[-_](\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/komari-monitor/komari-agent/blob/8fdab5b336c122de539124166224977dc232b8c9/monitoring/unit/gpu_linux.go#L249",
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
        index: 15698usize,
        id: "dd9628d9382027ca",
        pattern: "-mod[ =](\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/doc/dirs.go#L254",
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
        index: 13615usize,
        id: "728451747aed36e6",
        pattern: "os\\.getenv\\(['\"]([^'\"]+)['\"]\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/code/code.go",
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
        index: 16557usize,
        id: "88338a5cd55105a1",
        pattern: "(?i)\"areaPhoneId\"\\s*:\\s*\"\\+([0-9]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/HsukqiLee/MediaUnlockTest/blob/0567e6be3e086362213680200466d36bddc44e37/pkg/providers/WeTV.go#L28",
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
        index: 15922usize,
        id: "62fd9db8544bda27",
        pattern: "(?i)<title>(.*?)</title>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/CodeSyncr/nimbus/blob/1d7a8c356fd23c580382a4f43d97f6125a8c2172/internal/ai/client.go#L569",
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
        index: 1478usize,
        id: "a608bc9bc404df88",
        pattern: "(?i)<meta\\s+name=['|\"]?generator['|\"]?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/transform/metainject/hugogenerator.go",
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
        index: 16631usize,
        id: "08d2b60e01c8e227",
        pattern: "(?i)<tr[^>]*>(.*?)</tr>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/ingestion/component/chunker/qa.go#L200",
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
        index: 16632usize,
        id: "9d2956e7235c46b5",
        pattern: "(?i)<t[dh][^>]*>(.*?)</t[dh]>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/ingestion/component/chunker/qa.go#L201",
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
        index: 16109usize,
        id: "1b391cf283944efe",
        pattern: "--api-key[= ]\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L33",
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
        index: 1703usize,
        id: "a441a9c7a56f399b",
        pattern: "(?mi)\\r\\nUser-Agent: .+\\r\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/projectfile/project.go",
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
        index: 4560usize,
        id: "b562534bcc251f03",
        pattern: "@\\{.+?:.+?}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/secret.go",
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
        index: 16585usize,
        id: "54b172f7a9f6929a",
        pattern: "Embedding\\([a-z]+,(\\d+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/qidaoyigeren/cs-interview-flow/blob/add8efc638f3a19a2bfbabec32f51c3449d9b622/internal/engine/infinity/chunk.go#L337",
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
        index: 16373usize,
        id: "937800bb5aeb492b",
        pattern: "\\[\\] 0x[0-9a-f]+ \\[runtime_test\\.TestDebugLogSym\\+0x[0-9a-f]+ .*/debuglog_test\\.go:[0-9]+\\]\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mohamedaminemaatoug-art/BIMStreaming/blob/136343c2eef62f3c71695f6596c20bd37b0c5090/.tools/go/src/runtime/debuglog_test.go#L77",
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
        index: 8554usize,
        id: "47cdc7c567fdf82e",
        pattern: "\\|[a-zA-Z0-9_-]+=[^ \\t]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/imgconf/dockerfile/dockerfile.go",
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
        index: 7401usize,
        id: "822cfc03188c33aa",
        pattern: "\\[[0-9]+\\].*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/js/devtools/tsgen/scrape.go",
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
    fn setup_rust_4df95dc3178969c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4DF95DC3178969C3, GROUP_NAME, "count_rust_emoji_4df95dc3178969c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4df95dc3178969c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4df95dc3178969c3)]
    fn rust_4df95dc3178969c3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4df95dc3178969c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df95dc3178969c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF95DC3178969C3,
        GROUP_NAME,
        "count_rust_emoji_4df95dc3178969c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df95dc3178969c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df95dc3178969c3)]
    fn reference_4df95dc3178969c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df95dc3178969c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f42f5a3d9571c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F42F5A3D9571C2B,
        GROUP_NAME,
        "count_rust_entityid_4f42f5a3d9571c2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f42f5a3d9571c2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f42f5a3d9571c2b)]
    fn rust_4f42f5a3d9571c2b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f42f5a3d9571c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f42f5a3d9571c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F42F5A3D9571C2B,
        GROUP_NAME,
        "count_rust_entityid_4f42f5a3d9571c2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f42f5a3d9571c2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f42f5a3d9571c2b)]
    fn reference_4f42f5a3d9571c2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f42f5a3d9571c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fd9d5dc505e1d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FD9D5DC505E1D65,
        GROUP_NAME,
        "count_rust_pattern_4fd9d5dc505e1d65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fd9d5dc505e1d65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fd9d5dc505e1d65)]
    fn rust_4fd9d5dc505e1d65(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fd9d5dc505e1d65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd9d5dc505e1d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD9D5DC505E1D65,
        GROUP_NAME,
        "count_rust_pattern_4fd9d5dc505e1d65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd9d5dc505e1d65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd9d5dc505e1d65)]
    fn reference_4fd9d5dc505e1d65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd9d5dc505e1d65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58e1a07c9b612b9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58E1A07C9B612B9D,
        GROUP_NAME,
        "count_rust_id_leftrect_fill_58e1a07c9b612b9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58e1a07c9b612b9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58e1a07c9b612b9d)]
    fn rust_58e1a07c9b612b9d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58e1a07c9b612b9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58e1a07c9b612b9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58E1A07C9B612B9D,
        GROUP_NAME,
        "count_rust_id_leftrect_fill_58e1a07c9b612b9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58e1a07c9b612b9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58e1a07c9b612b9d)]
    fn reference_58e1a07c9b612b9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58e1a07c9b612b9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_662b2903ad40a4c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_662B2903AD40A4C7,
        GROUP_NAME,
        "count_rust_d_href_d_href_662b2903ad40a4c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_662b2903ad40a4c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_662b2903ad40a4c7)]
    fn rust_662b2903ad40a4c7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_662b2903ad40a4c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_662b2903ad40a4c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_662B2903AD40A4C7,
        GROUP_NAME,
        "count_rust_d_href_d_href_662b2903ad40a4c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_662b2903ad40a4c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_662b2903ad40a4c7)]
    fn reference_662b2903ad40a4c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_662b2903ad40a4c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b1a60edb15ac56c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B1A60EDB15AC56C,
        GROUP_NAME,
        "count_rust_cur_eq_8b1a60edb15ac56c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b1a60edb15ac56c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b1a60edb15ac56c)]
    fn rust_8b1a60edb15ac56c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b1a60edb15ac56c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b1a60edb15ac56c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B1A60EDB15AC56C,
        GROUP_NAME,
        "count_rust_cur_eq_8b1a60edb15ac56c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b1a60edb15ac56c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b1a60edb15ac56c)]
    fn reference_8b1a60edb15ac56c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b1a60edb15ac56c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef93fa2ec120a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF93FA2EC120A80,
        GROUP_NAME,
        "count_rust_id_rightrect_fill_8ef93fa2ec120a80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef93fa2ec120a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef93fa2ec120a80)]
    fn rust_8ef93fa2ec120a80(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef93fa2ec120a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef93fa2ec120a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF93FA2EC120A80,
        GROUP_NAME,
        "count_rust_id_rightrect_fill_8ef93fa2ec120a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef93fa2ec120a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef93fa2ec120a80)]
    fn reference_8ef93fa2ec120a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef93fa2ec120a80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4f52cb4d6bcc5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4F52CB4D6BCC5B5,
        GROUP_NAME,
        "count_rust_id_revisionrect_fill_a4f52cb4d6bcc5b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4f52cb4d6bcc5b5)]
    fn rust_a4f52cb4d6bcc5b5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4f52cb4d6bcc5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4f52cb4d6bcc5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4F52CB4D6BCC5B5,
        GROUP_NAME,
        "count_rust_id_revisionrect_fill_a4f52cb4d6bcc5b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4f52cb4d6bcc5b5)]
    fn reference_a4f52cb4d6bcc5b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4f52cb4d6bcc5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae72634c29bd24a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE72634C29BD24A1, GROUP_NAME, "count_rust_s_ae72634c29bd24a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae72634c29bd24a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae72634c29bd24a1)]
    fn rust_ae72634c29bd24a1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae72634c29bd24a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae72634c29bd24a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE72634C29BD24A1,
        GROUP_NAME,
        "count_rust_s_ae72634c29bd24a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae72634c29bd24a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae72634c29bd24a1)]
    fn reference_ae72634c29bd24a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae72634c29bd24a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b344e176df266324(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B344E176DF266324, GROUP_NAME, "count_rust_p_var_b344e176df266324")]
    #[bench::empty(args = (0usize), setup = setup_rust_b344e176df266324)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b344e176df266324)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b344e176df266324)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b344e176df266324)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b344e176df266324)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b344e176df266324)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b344e176df266324)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b344e176df266324)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b344e176df266324)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b344e176df266324)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b344e176df266324)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b344e176df266324)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b344e176df266324)]
    fn rust_b344e176df266324(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b344e176df266324"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b344e176df266324(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B344E176DF266324,
        GROUP_NAME,
        "count_rust_p_var_b344e176df266324"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b344e176df266324)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b344e176df266324)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b344e176df266324)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b344e176df266324)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b344e176df266324)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b344e176df266324)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b344e176df266324)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b344e176df266324)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b344e176df266324)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b344e176df266324)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b344e176df266324)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b344e176df266324)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b344e176df266324)]
    fn reference_b344e176df266324(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b344e176df266324"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b685da83962d27f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B685DA83962D27F6,
        GROUP_NAME,
        "count_rust_frombase64string_b685da83962d27f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b685da83962d27f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b685da83962d27f6)]
    fn rust_b685da83962d27f6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b685da83962d27f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b685da83962d27f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B685DA83962D27F6,
        GROUP_NAME,
        "count_rust_frombase64string_b685da83962d27f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b685da83962d27f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b685da83962d27f6)]
    fn reference_b685da83962d27f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b685da83962d27f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9e84bc6ba497ab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9E84BC6BA497AB2,
        GROUP_NAME,
        "count_rust_bundle_b9e84bc6ba497ab2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9e84bc6ba497ab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9e84bc6ba497ab2)]
    fn rust_b9e84bc6ba497ab2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9e84bc6ba497ab2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9e84bc6ba497ab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9E84BC6BA497AB2,
        GROUP_NAME,
        "count_rust_bundle_b9e84bc6ba497ab2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9e84bc6ba497ab2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9e84bc6ba497ab2)]
    fn reference_b9e84bc6ba497ab2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9e84bc6ba497ab2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb15c1465e31f54a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CB15C1465E31F54A, GROUP_NAME, "count_rust_uid_w_cb15c1465e31f54a")]
    #[bench::empty(args = (0usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb15c1465e31f54a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb15c1465e31f54a)]
    fn rust_cb15c1465e31f54a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb15c1465e31f54a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb15c1465e31f54a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB15C1465E31F54A,
        GROUP_NAME,
        "count_rust_uid_w_cb15c1465e31f54a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb15c1465e31f54a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb15c1465e31f54a)]
    fn reference_cb15c1465e31f54a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb15c1465e31f54a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d355598af1fd8130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D355598AF1FD8130,
        GROUP_NAME,
        "count_rust_messages_json_d355598af1fd8130"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d355598af1fd8130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d355598af1fd8130)]
    fn rust_d355598af1fd8130(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d355598af1fd8130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d355598af1fd8130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D355598AF1FD8130,
        GROUP_NAME,
        "count_rust_messages_json_d355598af1fd8130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d355598af1fd8130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d355598af1fd8130)]
    fn reference_d355598af1fd8130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d355598af1fd8130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee6fbc1acefdb4bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE6FBC1ACEFDB4BC, GROUP_NAME, "count_rust_s_ee6fbc1acefdb4bc")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee6fbc1acefdb4bc)]
    fn rust_ee6fbc1acefdb4bc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee6fbc1acefdb4bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee6fbc1acefdb4bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE6FBC1ACEFDB4BC,
        GROUP_NAME,
        "count_rust_s_ee6fbc1acefdb4bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee6fbc1acefdb4bc)]
    fn reference_ee6fbc1acefdb4bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee6fbc1acefdb4bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01e3290a71ad167c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01E3290A71AD167C,
        GROUP_NAME,
        "count_rust_i_script_01e3290a71ad167c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01e3290a71ad167c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01e3290a71ad167c)]
    fn rust_01e3290a71ad167c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01e3290a71ad167c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01e3290a71ad167c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01E3290A71AD167C,
        GROUP_NAME,
        "count_rust_i_script_01e3290a71ad167c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01e3290a71ad167c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01e3290a71ad167c)]
    fn reference_01e3290a71ad167c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01e3290a71ad167c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43dcdeb1941a2012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43DCDEB1941A2012,
        GROUP_NAME,
        "count_rust_mali_a_z_d_43dcdeb1941a2012"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43dcdeb1941a2012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43dcdeb1941a2012)]
    fn rust_43dcdeb1941a2012(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43dcdeb1941a2012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43dcdeb1941a2012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43DCDEB1941A2012,
        GROUP_NAME,
        "count_rust_mali_a_z_d_43dcdeb1941a2012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43dcdeb1941a2012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43dcdeb1941a2012)]
    fn reference_43dcdeb1941a2012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43dcdeb1941a2012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_382c890f62e01f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_382C890F62E01F02,
        GROUP_NAME,
        "count_rust_adreno_d_382c890f62e01f02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_382c890f62e01f02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_382c890f62e01f02)]
    fn rust_382c890f62e01f02(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_382c890f62e01f02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_382c890f62e01f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_382C890F62E01F02,
        GROUP_NAME,
        "count_rust_adreno_d_382c890f62e01f02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_382c890f62e01f02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_382c890f62e01f02)]
    fn reference_382c890f62e01f02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_382c890f62e01f02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9628d9382027ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DD9628D9382027CA, GROUP_NAME, "count_rust_mod_w_dd9628d9382027ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9628d9382027ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9628d9382027ca)]
    fn rust_dd9628d9382027ca(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9628d9382027ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9628d9382027ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9628D9382027CA,
        GROUP_NAME,
        "count_rust_mod_w_dd9628d9382027ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9628d9382027ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9628d9382027ca)]
    fn reference_dd9628d9382027ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9628d9382027ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_728451747aed36e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_728451747AED36E6,
        GROUP_NAME,
        "count_rust_os_getenv_728451747aed36e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_728451747aed36e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_728451747aed36e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_728451747aed36e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_728451747aed36e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_728451747aed36e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_728451747aed36e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_728451747aed36e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_728451747aed36e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_728451747aed36e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_728451747aed36e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_728451747aed36e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_728451747aed36e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_728451747aed36e6)]
    fn rust_728451747aed36e6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_728451747aed36e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_728451747aed36e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_728451747AED36E6,
        GROUP_NAME,
        "count_rust_os_getenv_728451747aed36e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_728451747aed36e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_728451747aed36e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_728451747aed36e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_728451747aed36e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_728451747aed36e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_728451747aed36e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_728451747aed36e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_728451747aed36e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_728451747aed36e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_728451747aed36e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_728451747aed36e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_728451747aed36e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_728451747aed36e6)]
    fn reference_728451747aed36e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_728451747aed36e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88338a5cd55105a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88338A5CD55105A1,
        GROUP_NAME,
        "count_rust_i_areaphoneid_s_s_88338a5cd55105a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88338a5cd55105a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88338a5cd55105a1)]
    fn rust_88338a5cd55105a1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88338a5cd55105a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88338a5cd55105a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88338A5CD55105A1,
        GROUP_NAME,
        "count_rust_i_areaphoneid_s_s_88338a5cd55105a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88338a5cd55105a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88338a5cd55105a1)]
    fn reference_88338a5cd55105a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88338a5cd55105a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62fd9db8544bda27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62FD9DB8544BDA27,
        GROUP_NAME,
        "count_rust_i_title_title_62fd9db8544bda27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62fd9db8544bda27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62fd9db8544bda27)]
    fn rust_62fd9db8544bda27(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62fd9db8544bda27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62fd9db8544bda27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62FD9DB8544BDA27,
        GROUP_NAME,
        "count_rust_i_title_title_62fd9db8544bda27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62fd9db8544bda27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62fd9db8544bda27)]
    fn reference_62fd9db8544bda27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62fd9db8544bda27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a608bc9bc404df88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A608BC9BC404DF88,
        GROUP_NAME,
        "count_rust_i_meta_s_name_a608bc9bc404df88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a608bc9bc404df88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a608bc9bc404df88)]
    fn rust_a608bc9bc404df88(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a608bc9bc404df88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a608bc9bc404df88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A608BC9BC404DF88,
        GROUP_NAME,
        "count_rust_i_meta_s_name_a608bc9bc404df88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a608bc9bc404df88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a608bc9bc404df88)]
    fn reference_a608bc9bc404df88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a608bc9bc404df88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08d2b60e01c8e227(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08D2B60E01C8E227,
        GROUP_NAME,
        "count_rust_i_tr_tr_08d2b60e01c8e227"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08d2b60e01c8e227)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08d2b60e01c8e227)]
    fn rust_08d2b60e01c8e227(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08d2b60e01c8e227"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08d2b60e01c8e227(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08D2B60E01C8E227,
        GROUP_NAME,
        "count_rust_i_tr_tr_08d2b60e01c8e227"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08d2b60e01c8e227)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08d2b60e01c8e227)]
    fn reference_08d2b60e01c8e227(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08d2b60e01c8e227"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d2956e7235c46b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D2956E7235C46B5,
        GROUP_NAME,
        "count_rust_i_t_dh_t_9d2956e7235c46b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2956e7235c46b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2956e7235c46b5)]
    fn rust_9d2956e7235c46b5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2956e7235c46b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2956e7235c46b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2956E7235C46B5,
        GROUP_NAME,
        "count_rust_i_t_dh_t_9d2956e7235c46b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2956e7235c46b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2956e7235c46b5)]
    fn reference_9d2956e7235c46b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2956e7235c46b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b391cf283944efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B391CF283944EFE,
        GROUP_NAME,
        "count_rust_api_key_s_1b391cf283944efe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b391cf283944efe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b391cf283944efe)]
    fn rust_1b391cf283944efe(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b391cf283944efe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b391cf283944efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B391CF283944EFE,
        GROUP_NAME,
        "count_rust_api_key_s_1b391cf283944efe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b391cf283944efe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b391cf283944efe)]
    fn reference_1b391cf283944efe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b391cf283944efe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a441a9c7a56f399b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A441A9C7A56F399B,
        GROUP_NAME,
        "count_rust_mi_r_nuser_agent_a441a9c7a56f399b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a441a9c7a56f399b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a441a9c7a56f399b)]
    fn rust_a441a9c7a56f399b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a441a9c7a56f399b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a441a9c7a56f399b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A441A9C7A56F399B,
        GROUP_NAME,
        "count_rust_mi_r_nuser_agent_a441a9c7a56f399b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a441a9c7a56f399b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a441a9c7a56f399b)]
    fn reference_a441a9c7a56f399b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a441a9c7a56f399b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b562534bcc251f03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B562534BCC251F03,
        GROUP_NAME,
        "count_rust_pattern_b562534bcc251f03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b562534bcc251f03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b562534bcc251f03)]
    fn rust_b562534bcc251f03(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b562534bcc251f03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b562534bcc251f03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B562534BCC251F03,
        GROUP_NAME,
        "count_rust_pattern_b562534bcc251f03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b562534bcc251f03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b562534bcc251f03)]
    fn reference_b562534bcc251f03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b562534bcc251f03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54b172f7a9f6929a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54B172F7A9F6929A,
        GROUP_NAME,
        "count_rust_embedding_a_z_d_54b172f7a9f6929a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54b172f7a9f6929a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54b172f7a9f6929a)]
    fn rust_54b172f7a9f6929a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54b172f7a9f6929a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54b172f7a9f6929a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54B172F7A9F6929A,
        GROUP_NAME,
        "count_rust_embedding_a_z_d_54b172f7a9f6929a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54b172f7a9f6929a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54b172f7a9f6929a)]
    fn reference_54b172f7a9f6929a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54b172f7a9f6929a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_937800bb5aeb492b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_937800BB5AEB492B,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_937800bb5aeb492b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_937800bb5aeb492b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_937800bb5aeb492b)]
    fn rust_937800bb5aeb492b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_937800bb5aeb492b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_937800bb5aeb492b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_937800BB5AEB492B,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_937800bb5aeb492b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_937800bb5aeb492b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_937800bb5aeb492b)]
    fn reference_937800bb5aeb492b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_937800bb5aeb492b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47cdc7c567fdf82e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47CDC7C567FDF82E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_47cdc7c567fdf82e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47cdc7c567fdf82e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47cdc7c567fdf82e)]
    fn rust_47cdc7c567fdf82e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47cdc7c567fdf82e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47cdc7c567fdf82e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47CDC7C567FDF82E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_47cdc7c567fdf82e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47cdc7c567fdf82e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47cdc7c567fdf82e)]
    fn reference_47cdc7c567fdf82e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47cdc7c567fdf82e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_822cfc03188c33aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_822CFC03188C33AA, GROUP_NAME, "count_rust_0_9_822cfc03188c33aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_822cfc03188c33aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_822cfc03188c33aa)]
    fn rust_822cfc03188c33aa(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_822cfc03188c33aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_822cfc03188c33aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_822CFC03188C33AA,
        GROUP_NAME,
        "count_rust_0_9_822cfc03188c33aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_822cfc03188c33aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_822cfc03188c33aa)]
    fn reference_822cfc03188c33aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_822cfc03188c33aa"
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
                criterion::BenchmarkId::new(RUST_4DF95DC3178969C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4df95dc3178969c3(regime);
                    bencher.iter(|| rust_4df95dc3178969c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF95DC3178969C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df95dc3178969c3(regime);
                    bencher.iter(|| reference_4df95dc3178969c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F42F5A3D9571C2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f42f5a3d9571c2b(regime);
                    bencher.iter(|| rust_4f42f5a3d9571c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F42F5A3D9571C2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f42f5a3d9571c2b(regime);
                    bencher.iter(|| reference_4f42f5a3d9571c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FD9D5DC505E1D65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fd9d5dc505e1d65(regime);
                    bencher.iter(|| rust_4fd9d5dc505e1d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD9D5DC505E1D65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd9d5dc505e1d65(regime);
                    bencher.iter(|| reference_4fd9d5dc505e1d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58E1A07C9B612B9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58e1a07c9b612b9d(regime);
                    bencher.iter(|| rust_58e1a07c9b612b9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58E1A07C9B612B9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58e1a07c9b612b9d(regime);
                    bencher.iter(|| reference_58e1a07c9b612b9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_662B2903AD40A4C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_662b2903ad40a4c7(regime);
                    bencher.iter(|| rust_662b2903ad40a4c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_662B2903AD40A4C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_662b2903ad40a4c7(regime);
                    bencher.iter(|| reference_662b2903ad40a4c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B1A60EDB15AC56C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b1a60edb15ac56c(regime);
                    bencher.iter(|| rust_8b1a60edb15ac56c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B1A60EDB15AC56C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b1a60edb15ac56c(regime);
                    bencher.iter(|| reference_8b1a60edb15ac56c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF93FA2EC120A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef93fa2ec120a80(regime);
                    bencher.iter(|| rust_8ef93fa2ec120a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF93FA2EC120A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef93fa2ec120a80(regime);
                    bencher.iter(|| reference_8ef93fa2ec120a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4F52CB4D6BCC5B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4f52cb4d6bcc5b5(regime);
                    bencher.iter(|| rust_a4f52cb4d6bcc5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4F52CB4D6BCC5B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4f52cb4d6bcc5b5(regime);
                    bencher.iter(|| reference_a4f52cb4d6bcc5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE72634C29BD24A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae72634c29bd24a1(regime);
                    bencher.iter(|| rust_ae72634c29bd24a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE72634C29BD24A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae72634c29bd24a1(regime);
                    bencher.iter(|| reference_ae72634c29bd24a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B344E176DF266324.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b344e176df266324(regime);
                    bencher.iter(|| rust_b344e176df266324(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B344E176DF266324.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b344e176df266324(regime);
                    bencher.iter(|| reference_b344e176df266324(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B685DA83962D27F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b685da83962d27f6(regime);
                    bencher.iter(|| rust_b685da83962d27f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B685DA83962D27F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b685da83962d27f6(regime);
                    bencher.iter(|| reference_b685da83962d27f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9E84BC6BA497AB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9e84bc6ba497ab2(regime);
                    bencher.iter(|| rust_b9e84bc6ba497ab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9E84BC6BA497AB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9e84bc6ba497ab2(regime);
                    bencher.iter(|| reference_b9e84bc6ba497ab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB15C1465E31F54A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb15c1465e31f54a(regime);
                    bencher.iter(|| rust_cb15c1465e31f54a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB15C1465E31F54A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb15c1465e31f54a(regime);
                    bencher.iter(|| reference_cb15c1465e31f54a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D355598AF1FD8130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d355598af1fd8130(regime);
                    bencher.iter(|| rust_d355598af1fd8130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D355598AF1FD8130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d355598af1fd8130(regime);
                    bencher.iter(|| reference_d355598af1fd8130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE6FBC1ACEFDB4BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee6fbc1acefdb4bc(regime);
                    bencher.iter(|| rust_ee6fbc1acefdb4bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE6FBC1ACEFDB4BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee6fbc1acefdb4bc(regime);
                    bencher.iter(|| reference_ee6fbc1acefdb4bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01E3290A71AD167C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01e3290a71ad167c(regime);
                    bencher.iter(|| rust_01e3290a71ad167c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01E3290A71AD167C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01e3290a71ad167c(regime);
                    bencher.iter(|| reference_01e3290a71ad167c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43DCDEB1941A2012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43dcdeb1941a2012(regime);
                    bencher.iter(|| rust_43dcdeb1941a2012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43DCDEB1941A2012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43dcdeb1941a2012(regime);
                    bencher.iter(|| reference_43dcdeb1941a2012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_382C890F62E01F02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_382c890f62e01f02(regime);
                    bencher.iter(|| rust_382c890f62e01f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_382C890F62E01F02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_382c890f62e01f02(regime);
                    bencher.iter(|| reference_382c890f62e01f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9628D9382027CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9628d9382027ca(regime);
                    bencher.iter(|| rust_dd9628d9382027ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9628D9382027CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9628d9382027ca(regime);
                    bencher.iter(|| reference_dd9628d9382027ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_728451747AED36E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_728451747aed36e6(regime);
                    bencher.iter(|| rust_728451747aed36e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_728451747AED36E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_728451747aed36e6(regime);
                    bencher.iter(|| reference_728451747aed36e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88338A5CD55105A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88338a5cd55105a1(regime);
                    bencher.iter(|| rust_88338a5cd55105a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88338A5CD55105A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88338a5cd55105a1(regime);
                    bencher.iter(|| reference_88338a5cd55105a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62FD9DB8544BDA27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62fd9db8544bda27(regime);
                    bencher.iter(|| rust_62fd9db8544bda27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62FD9DB8544BDA27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62fd9db8544bda27(regime);
                    bencher.iter(|| reference_62fd9db8544bda27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A608BC9BC404DF88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a608bc9bc404df88(regime);
                    bencher.iter(|| rust_a608bc9bc404df88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A608BC9BC404DF88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a608bc9bc404df88(regime);
                    bencher.iter(|| reference_a608bc9bc404df88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08D2B60E01C8E227.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08d2b60e01c8e227(regime);
                    bencher.iter(|| rust_08d2b60e01c8e227(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08D2B60E01C8E227.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08d2b60e01c8e227(regime);
                    bencher.iter(|| reference_08d2b60e01c8e227(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D2956E7235C46B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2956e7235c46b5(regime);
                    bencher.iter(|| rust_9d2956e7235c46b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2956E7235C46B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2956e7235c46b5(regime);
                    bencher.iter(|| reference_9d2956e7235c46b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B391CF283944EFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b391cf283944efe(regime);
                    bencher.iter(|| rust_1b391cf283944efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B391CF283944EFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b391cf283944efe(regime);
                    bencher.iter(|| reference_1b391cf283944efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A441A9C7A56F399B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a441a9c7a56f399b(regime);
                    bencher.iter(|| rust_a441a9c7a56f399b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A441A9C7A56F399B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a441a9c7a56f399b(regime);
                    bencher.iter(|| reference_a441a9c7a56f399b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B562534BCC251F03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b562534bcc251f03(regime);
                    bencher.iter(|| rust_b562534bcc251f03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B562534BCC251F03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b562534bcc251f03(regime);
                    bencher.iter(|| reference_b562534bcc251f03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54B172F7A9F6929A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54b172f7a9f6929a(regime);
                    bencher.iter(|| rust_54b172f7a9f6929a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54B172F7A9F6929A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54b172f7a9f6929a(regime);
                    bencher.iter(|| reference_54b172f7a9f6929a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_937800BB5AEB492B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_937800bb5aeb492b(regime);
                    bencher.iter(|| rust_937800bb5aeb492b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_937800BB5AEB492B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_937800bb5aeb492b(regime);
                    bencher.iter(|| reference_937800bb5aeb492b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47CDC7C567FDF82E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47cdc7c567fdf82e(regime);
                    bencher.iter(|| rust_47cdc7c567fdf82e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47CDC7C567FDF82E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47cdc7c567fdf82e(regime);
                    bencher.iter(|| reference_47cdc7c567fdf82e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_822CFC03188C33AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_822cfc03188c33aa(regime);
                    bencher.iter(|| rust_822cfc03188c33aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_822CFC03188C33AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_822cfc03188c33aa(regime);
                    bencher.iter(|| reference_822cfc03188c33aa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4DF95DC3178969C3 , REFERENCE_4DF95DC3178969C3 , RUST_4F42F5A3D9571C2B , REFERENCE_4F42F5A3D9571C2B , RUST_4FD9D5DC505E1D65 , REFERENCE_4FD9D5DC505E1D65 , RUST_58E1A07C9B612B9D , REFERENCE_58E1A07C9B612B9D , RUST_662B2903AD40A4C7 , REFERENCE_662B2903AD40A4C7 , RUST_8B1A60EDB15AC56C , REFERENCE_8B1A60EDB15AC56C , RUST_8EF93FA2EC120A80 , REFERENCE_8EF93FA2EC120A80 , RUST_A4F52CB4D6BCC5B5 , REFERENCE_A4F52CB4D6BCC5B5 , RUST_AE72634C29BD24A1 , REFERENCE_AE72634C29BD24A1 , RUST_B344E176DF266324 , REFERENCE_B344E176DF266324 , RUST_B685DA83962D27F6 , REFERENCE_B685DA83962D27F6 , RUST_B9E84BC6BA497AB2 , REFERENCE_B9E84BC6BA497AB2 , RUST_CB15C1465E31F54A , REFERENCE_CB15C1465E31F54A , RUST_D355598AF1FD8130 , REFERENCE_D355598AF1FD8130 , RUST_EE6FBC1ACEFDB4BC , REFERENCE_EE6FBC1ACEFDB4BC , RUST_01E3290A71AD167C , REFERENCE_01E3290A71AD167C , RUST_43DCDEB1941A2012 , REFERENCE_43DCDEB1941A2012 , RUST_382C890F62E01F02 , REFERENCE_382C890F62E01F02 , RUST_DD9628D9382027CA , REFERENCE_DD9628D9382027CA , RUST_728451747AED36E6 , REFERENCE_728451747AED36E6 , RUST_88338A5CD55105A1 , REFERENCE_88338A5CD55105A1 , RUST_62FD9DB8544BDA27 , REFERENCE_62FD9DB8544BDA27 , RUST_A608BC9BC404DF88 , REFERENCE_A608BC9BC404DF88 , RUST_08D2B60E01C8E227 , REFERENCE_08D2B60E01C8E227 , RUST_9D2956E7235C46B5 , REFERENCE_9D2956E7235C46B5 , RUST_1B391CF283944EFE , REFERENCE_1B391CF283944EFE , RUST_A441A9C7A56F399B , REFERENCE_A441A9C7A56F399B , RUST_B562534BCC251F03 , REFERENCE_B562534BCC251F03 , RUST_54B172F7A9F6929A , REFERENCE_54B172F7A9F6929A , RUST_937800BB5AEB492B , REFERENCE_937800BB5AEB492B , RUST_47CDC7C567FDF82E , REFERENCE_47CDC7C567FDF82E , RUST_822CFC03188C33AA , REFERENCE_822CFC03188C33AA] , } , } ,);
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
