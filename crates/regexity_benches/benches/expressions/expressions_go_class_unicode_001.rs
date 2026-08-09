//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_unicode_001";
regexity::regex!(Native0, "[^a-zA-Z0-9-\\.]", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^a-zA-Z0-9-\\.]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^a-zA-Z0-9._-]", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^a-zA-Z0-9._-]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^A-Z0-9_]", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^A-Z0-9_]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^a-zA-Z0-9-]", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^a-zA-Z0-9-]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[[:^ascii:]/\\\\<>:\"|?*]", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[[:^ascii:]/\\\\<>:\"|?*]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^0-9a-zA-Z_`]", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^0-9a-zA-Z_`]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^-\\w.]", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^-\\w.]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^\\w.-_]", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^\\w.-_]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^\\pL\\pN_.-]", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^\\pL\\pN_.-]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^_\\pN\\pL]", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^_\\pN\\pL]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\s\\\\/:?*]", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\s\\\\/:?*]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^a-zA-Z0-9-:._=\\p{L}]", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^a-zA-Z0-9-:._=\\p{L}]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^A-Za-z0-9._-]", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^A-Za-z0-9._-]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^A-Za-z0-9_:\\-]", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^A-Za-z0-9_:\\-]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^a-zA-Z0-9-_./\\p{L}]", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^a-zA-Z0-9-_./\\p{L}]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^\\w-]", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^\\w-]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[^\\w.]", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[^\\w.]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^a-zA-Z_\\-0-9\\.;=]", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^a-zA-Z_\\-0-9\\.;=]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[^-_.a-z0-9A-Z]", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[^-_.a-z0-9A-Z]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^a-zA-Z\\d_.-]", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^a-zA-Z\\d_.-]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^0-9a-zA-Z_:@#${}`]", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^0-9a-zA-Z_:@#${}`]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^\\w@%+=:,./-]", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^\\w@%+=:,./-]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, ".", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, ".", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^-a-z0-9.]", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^-a-z0-9.]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^0-9/+-]", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^0-9/+-]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^-._a-zA-Z0-9]", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^-._a-zA-Z0-9]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[\u{200b}\u{200c}\u{200d}\u{feff}]", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[\u{200b}\u{200c}\u{200d}\u{feff}]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^a-zA-z0-9\\-_\\.]", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^a-zA-z0-9\\-_\\.]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^[:digit:].]", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^[:digit:].]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "['`´]", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "['`´]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "[^A-Za-z0-9_.,:/\\@\u{80}-\u{ffff}FFFF\n-]",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "[^A-Za-z0-9_.,:/\\@\u{80}-\u{ffff}FFFF\n-]",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^a-zA-Z0-9+=,.@_-]", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^a-zA-Z0-9+=,.@_-]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6080usize,
        id: "1174856b7c1a5732",
        pattern: "[^a-zA-Z0-9-\\.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/derper/cert.go",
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
        index: 6087usize,
        id: "15aa2a54adb36edf",
        pattern: "[^a-zA-Z0-9._-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/.github/actions/build-docker-images/scripts/main.go",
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
        index: 5930usize,
        id: "1ad25a32608bd4c2",
        pattern: "[^A-Z0-9_]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 6081usize,
        id: "24f81cb230cda5e4",
        pattern: "[^a-zA-Z0-9-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/dynamic-resource-allocation/leaderelection/leaderelection.go",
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
        index: 5609usize,
        id: "2def76cda7b53012",
        pattern: "[[:^ascii:]/\\\\<>:\"|?*]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/funcs.go",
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
        index: 5918usize,
        id: "34d4f630e94ef194",
        pattern: "[^0-9a-zA-Z_`]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/iotdb/iotdb.go",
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
        index: 5878usize,
        id: "3afc99f6ee35af37",
        pattern: "[^-\\w.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/version.go",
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
        index: 6017usize,
        id: "3b62754907622e84",
        pattern: "[^\\w.-_]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/modules/caddypki/acmeserver/acmeserver.go",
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
        index: 16683usize,
        id: "3c7b8c6bb67a9bcd",
        pattern: "[^\\pL\\pN_.-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/acrbaran/rag-backend/blob/f46618030d2b91be8ceb4779588e2e0d67ca831a/internal/service/document/document.go#L201",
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
        index: 6046usize,
        id: "4959136dea049e9a",
        pattern: "[^_\\pN\\pL]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/var_put.go",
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
        index: 5737usize,
        id: "4e94beb83a4c6386",
        pattern: "[\\s\\\\/:?*]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/bisync/bilib/canonical.go",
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
        index: 6079usize,
        id: "63a482af13914250",
        pattern: "[^a-zA-Z0-9-:._=\\p{L}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/serializers/graphite/graphite.go",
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
        index: 15926usize,
        id: "75949c69d6af99df",
        pattern: "[^A-Za-z0-9._-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vtmocanu/uzi/blob/303ff68dfd708a66a5416d6400da6542b9410b51/api/internal/agentsource/parser.go#L141",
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
        index: 16001usize,
        id: "7880e14dcca4e397",
        pattern: "[^A-Za-z0-9_:\\-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/crabbox/blob/44cdd7f706bb9bdf5eec09ce99075d063a8ab4d1/internal/providers/scaleway/tags.go#L19",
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
        index: 6082usize,
        id: "826d40e42b993688",
        pattern: "[^a-zA-Z0-9-_./\\p{L}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/opentsdb/opentsdb.go",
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
        index: 6015usize,
        id: "8d8e75dc547d28ff",
        pattern: "[^\\w-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/issue/template/template.go",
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
        index: 15728usize,
        id: "8d98b5dc5485ea44",
        pattern: "[^\\w.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/link/internal/wasm/asm.go#L603",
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
        index: 6111usize,
        id: "8f7d5279280f89b5",
        pattern: "[^a-zA-Z_\\-0-9\\.;=]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/statsd/statsd.go",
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
        index: 16636usize,
        id: "9748a2cfdc026a7b",
        pattern: "[^-_.a-z0-9A-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-workflows/blob/bde5adf915fbc2600a49e6e864a699544fb91368/workflow/creator/creator.go#L70",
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
        index: 6107usize,
        id: "97aa36878340c22f",
        pattern: "[^a-zA-Z\\d_.-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/wavefront/wavefront.go",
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
        index: 5917usize,
        id: "a7cb8987f109d00d",
        pattern: "[^0-9a-zA-Z_:@#${}`]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/iotdb/iotdb.go",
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
        index: 6019usize,
        id: "a963827a8ee9bcb9",
        pattern: "[^\\w@%+=:,./-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/FiloSottile/age/blob/706dfc1e799a03443ae46023502bd88d4e9e324f/cmd/age/age.go",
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
        index: 16710usize,
        id: "af63a34c86018bb1",
        pattern: ".",
        engine: "Go regexp (RE2)",
        url: "https://github.com/praetorian-inc/titus/blob/b4f205c445c641589df71d40c665080bc8061bb7/pkg/scoring/engine_test.go#L31",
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
        index: 5882usize,
        id: "b239e0e185e5f068",
        pattern: "[^-a-z0-9.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/applicationset/utils/template_functions.go",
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
        index: 5904usize,
        id: "ba0b966794f4f97e",
        pattern: "[^0-9/+-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 5872usize,
        id: "c2b707cd4239e7dd",
        pattern: "[^-._a-zA-Z0-9]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/k3s-io/k3s/blob/33c19246e5c14cac5a4d839b2b8d5773f7173f46/pkg/etcd/snapshot/types.go",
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
        index: 16217usize,
        id: "c512a7a079dc7ce8",
        pattern: "[\u{200b}\u{200c}\u{200d}\u{feff}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L25",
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
        index: 16094usize,
        id: "c7c115701e1f2603",
        pattern: "[^a-zA-z0-9\\-_\\.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana-app-sdk/blob/0e0b18ff203f45757e907f5fc19d43bc2202d047/resource/metadata.go#L64",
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
        index: 5962usize,
        id: "d1c111a61d301c7e",
        pattern: "[^[:digit:].]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/instrumental/instrumental.go",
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
        index: 5388usize,
        id: "d2bdfb8c821aadfa",
        pattern: "['`´]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/user/user.go",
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
        index: 5945usize,
        id: "d6dbef55502a8646",
        pattern: "[^A-Za-z0-9_.,:/\\@\u{80}-\u{ffff}FFFF\n-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/sftp/sftp.go",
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
        index: 6076usize,
        id: "e42c47f79203529f",
        pattern: "[^a-zA-Z0-9+=,.@_-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/builtin/logical/aws/secret_access_keys.go",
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
    fn setup_rust_1174856b7c1a5732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1174856B7C1A5732,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1174856b7c1a5732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1174856b7c1a5732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1174856b7c1a5732)]
    fn rust_1174856b7c1a5732(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1174856b7c1a5732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1174856b7c1a5732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1174856B7C1A5732,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1174856b7c1a5732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1174856b7c1a5732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1174856b7c1a5732)]
    fn reference_1174856b7c1a5732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1174856b7c1a5732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15aa2a54adb36edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15AA2A54ADB36EDF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_15aa2a54adb36edf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15aa2a54adb36edf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15aa2a54adb36edf)]
    fn rust_15aa2a54adb36edf(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15aa2a54adb36edf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15aa2a54adb36edf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15AA2A54ADB36EDF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_15aa2a54adb36edf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15aa2a54adb36edf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15aa2a54adb36edf)]
    fn reference_15aa2a54adb36edf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15aa2a54adb36edf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ad25a32608bd4c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AD25A32608BD4C2,
        GROUP_NAME,
        "count_rust_a_z0_9_1ad25a32608bd4c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ad25a32608bd4c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ad25a32608bd4c2)]
    fn rust_1ad25a32608bd4c2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ad25a32608bd4c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ad25a32608bd4c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AD25A32608BD4C2,
        GROUP_NAME,
        "count_rust_a_z0_9_1ad25a32608bd4c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ad25a32608bd4c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ad25a32608bd4c2)]
    fn reference_1ad25a32608bd4c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ad25a32608bd4c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24f81cb230cda5e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24F81CB230CDA5E4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_24f81cb230cda5e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24f81cb230cda5e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24f81cb230cda5e4)]
    fn rust_24f81cb230cda5e4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24f81cb230cda5e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24f81cb230cda5e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24F81CB230CDA5E4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_24f81cb230cda5e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24f81cb230cda5e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24f81cb230cda5e4)]
    fn reference_24f81cb230cda5e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24f81cb230cda5e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2def76cda7b53012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2DEF76CDA7B53012, GROUP_NAME, "count_rust_ascii_2def76cda7b53012")]
    #[bench::empty(args = (0usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2def76cda7b53012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2def76cda7b53012)]
    fn rust_2def76cda7b53012(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2def76cda7b53012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2def76cda7b53012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DEF76CDA7B53012,
        GROUP_NAME,
        "count_rust_ascii_2def76cda7b53012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2def76cda7b53012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2def76cda7b53012)]
    fn reference_2def76cda7b53012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2def76cda7b53012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34d4f630e94ef194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34D4F630E94EF194,
        GROUP_NAME,
        "count_rust_0_9a_za_z_34d4f630e94ef194"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34d4f630e94ef194)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34d4f630e94ef194)]
    fn rust_34d4f630e94ef194(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34d4f630e94ef194"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34d4f630e94ef194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34D4F630E94EF194,
        GROUP_NAME,
        "count_rust_0_9a_za_z_34d4f630e94ef194"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34d4f630e94ef194)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34d4f630e94ef194)]
    fn reference_34d4f630e94ef194(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34d4f630e94ef194"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3afc99f6ee35af37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3AFC99F6EE35AF37, GROUP_NAME, "count_rust_w_3afc99f6ee35af37")]
    #[bench::empty(args = (0usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3afc99f6ee35af37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3afc99f6ee35af37)]
    fn rust_3afc99f6ee35af37(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3afc99f6ee35af37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3afc99f6ee35af37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AFC99F6EE35AF37,
        GROUP_NAME,
        "count_rust_w_3afc99f6ee35af37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3afc99f6ee35af37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3afc99f6ee35af37)]
    fn reference_3afc99f6ee35af37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3afc99f6ee35af37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b62754907622e84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3B62754907622E84, GROUP_NAME, "count_rust_w_3b62754907622e84")]
    #[bench::empty(args = (0usize), setup = setup_rust_3b62754907622e84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b62754907622e84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b62754907622e84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b62754907622e84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b62754907622e84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b62754907622e84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b62754907622e84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b62754907622e84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b62754907622e84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b62754907622e84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b62754907622e84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b62754907622e84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b62754907622e84)]
    fn rust_3b62754907622e84(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b62754907622e84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b62754907622e84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B62754907622E84,
        GROUP_NAME,
        "count_rust_w_3b62754907622e84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b62754907622e84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b62754907622e84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b62754907622e84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b62754907622e84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b62754907622e84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b62754907622e84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b62754907622e84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b62754907622e84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b62754907622e84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b62754907622e84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b62754907622e84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b62754907622e84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b62754907622e84)]
    fn reference_3b62754907622e84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b62754907622e84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c7b8c6bb67a9bcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C7B8C6BB67A9BCD, GROUP_NAME, "count_rust_pl_pn_3c7b8c6bb67a9bcd")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c7b8c6bb67a9bcd)]
    fn rust_3c7b8c6bb67a9bcd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c7b8c6bb67a9bcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c7b8c6bb67a9bcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C7B8C6BB67A9BCD,
        GROUP_NAME,
        "count_rust_pl_pn_3c7b8c6bb67a9bcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c7b8c6bb67a9bcd)]
    fn reference_3c7b8c6bb67a9bcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c7b8c6bb67a9bcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4959136dea049e9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4959136DEA049E9A, GROUP_NAME, "count_rust_pn_pl_4959136dea049e9a")]
    #[bench::empty(args = (0usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4959136dea049e9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4959136dea049e9a)]
    fn rust_4959136dea049e9a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4959136dea049e9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4959136dea049e9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4959136DEA049E9A,
        GROUP_NAME,
        "count_rust_pn_pl_4959136dea049e9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4959136dea049e9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4959136dea049e9a)]
    fn reference_4959136dea049e9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4959136dea049e9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e94beb83a4c6386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E94BEB83A4C6386, GROUP_NAME, "count_rust_s_4e94beb83a4c6386")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e94beb83a4c6386)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e94beb83a4c6386)]
    fn rust_4e94beb83a4c6386(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e94beb83a4c6386"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e94beb83a4c6386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E94BEB83A4C6386,
        GROUP_NAME,
        "count_rust_s_4e94beb83a4c6386"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e94beb83a4c6386)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e94beb83a4c6386)]
    fn reference_4e94beb83a4c6386(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e94beb83a4c6386"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63a482af13914250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63A482AF13914250,
        GROUP_NAME,
        "count_rust_a_za_z0_9_63a482af13914250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63a482af13914250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63a482af13914250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63a482af13914250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63a482af13914250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63a482af13914250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63a482af13914250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63a482af13914250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63a482af13914250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63a482af13914250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63a482af13914250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63a482af13914250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63a482af13914250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63a482af13914250)]
    fn rust_63a482af13914250(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63a482af13914250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63a482af13914250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63A482AF13914250,
        GROUP_NAME,
        "count_rust_a_za_z0_9_63a482af13914250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63a482af13914250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63a482af13914250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63a482af13914250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63a482af13914250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63a482af13914250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63a482af13914250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63a482af13914250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63a482af13914250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63a482af13914250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63a482af13914250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63a482af13914250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63a482af13914250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63a482af13914250)]
    fn reference_63a482af13914250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63a482af13914250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75949c69d6af99df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75949C69D6AF99DF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_75949c69d6af99df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75949c69d6af99df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75949c69d6af99df)]
    fn rust_75949c69d6af99df(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75949c69d6af99df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75949c69d6af99df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75949C69D6AF99DF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_75949c69d6af99df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75949c69d6af99df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75949c69d6af99df)]
    fn reference_75949c69d6af99df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75949c69d6af99df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7880e14dcca4e397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7880E14DCCA4E397,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7880e14dcca4e397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7880e14dcca4e397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7880e14dcca4e397)]
    fn rust_7880e14dcca4e397(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7880e14dcca4e397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7880e14dcca4e397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7880E14DCCA4E397,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7880e14dcca4e397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7880e14dcca4e397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7880e14dcca4e397)]
    fn reference_7880e14dcca4e397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7880e14dcca4e397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_826d40e42b993688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_826D40E42B993688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_826d40e42b993688"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_826d40e42b993688)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_826d40e42b993688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_826d40e42b993688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_826d40e42b993688)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_826d40e42b993688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_826d40e42b993688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_826d40e42b993688)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_826d40e42b993688)]
    #[bench::space_run(args = (8usize), setup = setup_rust_826d40e42b993688)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_826d40e42b993688)]
    #[bench::alternating(args = (10usize), setup = setup_rust_826d40e42b993688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_826d40e42b993688)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_826d40e42b993688)]
    fn rust_826d40e42b993688(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_826d40e42b993688"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_826d40e42b993688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_826D40E42B993688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_826d40e42b993688"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_826d40e42b993688)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_826d40e42b993688)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_826d40e42b993688)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_826d40e42b993688)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_826d40e42b993688)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_826d40e42b993688)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_826d40e42b993688)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_826d40e42b993688)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_826d40e42b993688)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_826d40e42b993688)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_826d40e42b993688)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_826d40e42b993688)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_826d40e42b993688)]
    fn reference_826d40e42b993688(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_826d40e42b993688"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d8e75dc547d28ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D8E75DC547D28FF, GROUP_NAME, "count_rust_w_8d8e75dc547d28ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d8e75dc547d28ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d8e75dc547d28ff)]
    fn rust_8d8e75dc547d28ff(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d8e75dc547d28ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d8e75dc547d28ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D8E75DC547D28FF,
        GROUP_NAME,
        "count_rust_w_8d8e75dc547d28ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d8e75dc547d28ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d8e75dc547d28ff)]
    fn reference_8d8e75dc547d28ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d8e75dc547d28ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d98b5dc5485ea44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D98B5DC5485EA44, GROUP_NAME, "count_rust_w_8d98b5dc5485ea44")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d98b5dc5485ea44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d98b5dc5485ea44)]
    fn rust_8d98b5dc5485ea44(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d98b5dc5485ea44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d98b5dc5485ea44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D98B5DC5485EA44,
        GROUP_NAME,
        "count_rust_w_8d98b5dc5485ea44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d98b5dc5485ea44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d98b5dc5485ea44)]
    fn reference_8d98b5dc5485ea44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d98b5dc5485ea44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f7d5279280f89b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F7D5279280F89B5,
        GROUP_NAME,
        "count_rust_a_za_z_0_8f7d5279280f89b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f7d5279280f89b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f7d5279280f89b5)]
    fn rust_8f7d5279280f89b5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f7d5279280f89b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f7d5279280f89b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F7D5279280F89B5,
        GROUP_NAME,
        "count_rust_a_za_z_0_8f7d5279280f89b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f7d5279280f89b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f7d5279280f89b5)]
    fn reference_8f7d5279280f89b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f7d5279280f89b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9748a2cfdc026a7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9748A2CFDC026A7B,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_9748a2cfdc026a7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9748a2cfdc026a7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9748a2cfdc026a7b)]
    fn rust_9748a2cfdc026a7b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9748a2cfdc026a7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9748a2cfdc026a7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9748A2CFDC026A7B,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_9748a2cfdc026a7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9748a2cfdc026a7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9748a2cfdc026a7b)]
    fn reference_9748a2cfdc026a7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9748a2cfdc026a7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97aa36878340c22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97AA36878340C22F,
        GROUP_NAME,
        "count_rust_a_za_z_d_97aa36878340c22f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97aa36878340c22f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97aa36878340c22f)]
    fn rust_97aa36878340c22f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97aa36878340c22f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97aa36878340c22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97AA36878340C22F,
        GROUP_NAME,
        "count_rust_a_za_z_d_97aa36878340c22f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97aa36878340c22f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97aa36878340c22f)]
    fn reference_97aa36878340c22f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97aa36878340c22f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7cb8987f109d00d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7CB8987F109D00D,
        GROUP_NAME,
        "count_rust_0_9a_za_z_a7cb8987f109d00d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7cb8987f109d00d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7cb8987f109d00d)]
    fn rust_a7cb8987f109d00d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7cb8987f109d00d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7cb8987f109d00d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7CB8987F109D00D,
        GROUP_NAME,
        "count_rust_0_9a_za_z_a7cb8987f109d00d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7cb8987f109d00d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7cb8987f109d00d)]
    fn reference_a7cb8987f109d00d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7cb8987f109d00d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a963827a8ee9bcb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A963827A8EE9BCB9, GROUP_NAME, "count_rust_w_a963827a8ee9bcb9")]
    #[bench::empty(args = (0usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a963827a8ee9bcb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a963827a8ee9bcb9)]
    fn rust_a963827a8ee9bcb9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a963827a8ee9bcb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a963827a8ee9bcb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A963827A8EE9BCB9,
        GROUP_NAME,
        "count_rust_w_a963827a8ee9bcb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a963827a8ee9bcb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a963827a8ee9bcb9)]
    fn reference_a963827a8ee9bcb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a963827a8ee9bcb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af63a34c86018bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF63A34C86018BB1,
        GROUP_NAME,
        "count_rust_pattern_af63a34c86018bb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af63a34c86018bb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af63a34c86018bb1)]
    fn rust_af63a34c86018bb1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af63a34c86018bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af63a34c86018bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF63A34C86018BB1,
        GROUP_NAME,
        "count_rust_pattern_af63a34c86018bb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af63a34c86018bb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af63a34c86018bb1)]
    fn reference_af63a34c86018bb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af63a34c86018bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b239e0e185e5f068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B239E0E185E5F068,
        GROUP_NAME,
        "count_rust_a_z0_9_b239e0e185e5f068"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b239e0e185e5f068)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b239e0e185e5f068)]
    fn rust_b239e0e185e5f068(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b239e0e185e5f068"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b239e0e185e5f068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B239E0E185E5F068,
        GROUP_NAME,
        "count_rust_a_z0_9_b239e0e185e5f068"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b239e0e185e5f068)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b239e0e185e5f068)]
    fn reference_b239e0e185e5f068(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b239e0e185e5f068"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba0b966794f4f97e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA0B966794F4F97E, GROUP_NAME, "count_rust_0_9_ba0b966794f4f97e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba0b966794f4f97e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba0b966794f4f97e)]
    fn rust_ba0b966794f4f97e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba0b966794f4f97e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba0b966794f4f97e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA0B966794F4F97E,
        GROUP_NAME,
        "count_rust_0_9_ba0b966794f4f97e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba0b966794f4f97e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba0b966794f4f97e)]
    fn reference_ba0b966794f4f97e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba0b966794f4f97e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2b707cd4239e7dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2B707CD4239E7DD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c2b707cd4239e7dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2b707cd4239e7dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2b707cd4239e7dd)]
    fn rust_c2b707cd4239e7dd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2b707cd4239e7dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2b707cd4239e7dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2B707CD4239E7DD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c2b707cd4239e7dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2b707cd4239e7dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2b707cd4239e7dd)]
    fn reference_c2b707cd4239e7dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2b707cd4239e7dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c512a7a079dc7ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C512A7A079DC7CE8,
        GROUP_NAME,
        "count_rust_pattern_c512a7a079dc7ce8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c512a7a079dc7ce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c512a7a079dc7ce8)]
    fn rust_c512a7a079dc7ce8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c512a7a079dc7ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c512a7a079dc7ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C512A7A079DC7CE8,
        GROUP_NAME,
        "count_rust_pattern_c512a7a079dc7ce8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c512a7a079dc7ce8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c512a7a079dc7ce8)]
    fn reference_c512a7a079dc7ce8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c512a7a079dc7ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7c115701e1f2603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7C115701E1F2603,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7c115701e1f2603"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7c115701e1f2603)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7c115701e1f2603)]
    fn rust_c7c115701e1f2603(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7c115701e1f2603"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7c115701e1f2603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7C115701E1F2603,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7c115701e1f2603"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7c115701e1f2603)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7c115701e1f2603)]
    fn reference_c7c115701e1f2603(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7c115701e1f2603"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1c111a61d301c7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D1C111A61D301C7E, GROUP_NAME, "count_rust_digit_d1c111a61d301c7e")]
    #[bench::empty(args = (0usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1c111a61d301c7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1c111a61d301c7e)]
    fn rust_d1c111a61d301c7e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1c111a61d301c7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1c111a61d301c7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1C111A61D301C7E,
        GROUP_NAME,
        "count_rust_digit_d1c111a61d301c7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1c111a61d301c7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1c111a61d301c7e)]
    fn reference_d1c111a61d301c7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1c111a61d301c7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2bdfb8c821aadfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2BDFB8C821AADFA,
        GROUP_NAME,
        "count_rust_pattern_d2bdfb8c821aadfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2bdfb8c821aadfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2bdfb8c821aadfa)]
    fn rust_d2bdfb8c821aadfa(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2bdfb8c821aadfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2bdfb8c821aadfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2BDFB8C821AADFA,
        GROUP_NAME,
        "count_rust_pattern_d2bdfb8c821aadfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2bdfb8c821aadfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2bdfb8c821aadfa)]
    fn reference_d2bdfb8c821aadfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2bdfb8c821aadfa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6dbef55502a8646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6DBEF55502A8646,
        GROUP_NAME,
        "count_go_a_za_z0_9_d6dbef55502a8646"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6dbef55502a8646)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6dbef55502a8646)]
    fn native_d6dbef55502a8646(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6dbef55502a8646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6dbef55502a8646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6DBEF55502A8646,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d6dbef55502a8646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6dbef55502a8646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6dbef55502a8646)]
    fn rust_d6dbef55502a8646(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6dbef55502a8646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6dbef55502a8646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6DBEF55502A8646,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d6dbef55502a8646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6dbef55502a8646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6dbef55502a8646)]
    fn reference_d6dbef55502a8646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6dbef55502a8646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e42c47f79203529f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E42C47F79203529F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e42c47f79203529f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e42c47f79203529f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e42c47f79203529f)]
    fn rust_e42c47f79203529f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e42c47f79203529f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e42c47f79203529f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E42C47F79203529F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e42c47f79203529f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e42c47f79203529f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e42c47f79203529f)]
    fn reference_e42c47f79203529f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e42c47f79203529f"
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
                criterion::BenchmarkId::new(RUST_1174856B7C1A5732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1174856b7c1a5732(regime);
                    bencher.iter(|| rust_1174856b7c1a5732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1174856B7C1A5732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1174856b7c1a5732(regime);
                    bencher.iter(|| reference_1174856b7c1a5732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15AA2A54ADB36EDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15aa2a54adb36edf(regime);
                    bencher.iter(|| rust_15aa2a54adb36edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15AA2A54ADB36EDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15aa2a54adb36edf(regime);
                    bencher.iter(|| reference_15aa2a54adb36edf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AD25A32608BD4C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ad25a32608bd4c2(regime);
                    bencher.iter(|| rust_1ad25a32608bd4c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AD25A32608BD4C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ad25a32608bd4c2(regime);
                    bencher.iter(|| reference_1ad25a32608bd4c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24F81CB230CDA5E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24f81cb230cda5e4(regime);
                    bencher.iter(|| rust_24f81cb230cda5e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24F81CB230CDA5E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24f81cb230cda5e4(regime);
                    bencher.iter(|| reference_24f81cb230cda5e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DEF76CDA7B53012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2def76cda7b53012(regime);
                    bencher.iter(|| rust_2def76cda7b53012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DEF76CDA7B53012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2def76cda7b53012(regime);
                    bencher.iter(|| reference_2def76cda7b53012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34D4F630E94EF194.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34d4f630e94ef194(regime);
                    bencher.iter(|| rust_34d4f630e94ef194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34D4F630E94EF194.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34d4f630e94ef194(regime);
                    bencher.iter(|| reference_34d4f630e94ef194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AFC99F6EE35AF37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3afc99f6ee35af37(regime);
                    bencher.iter(|| rust_3afc99f6ee35af37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AFC99F6EE35AF37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3afc99f6ee35af37(regime);
                    bencher.iter(|| reference_3afc99f6ee35af37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B62754907622E84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b62754907622e84(regime);
                    bencher.iter(|| rust_3b62754907622e84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B62754907622E84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b62754907622e84(regime);
                    bencher.iter(|| reference_3b62754907622e84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C7B8C6BB67A9BCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c7b8c6bb67a9bcd(regime);
                    bencher.iter(|| rust_3c7b8c6bb67a9bcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C7B8C6BB67A9BCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c7b8c6bb67a9bcd(regime);
                    bencher.iter(|| reference_3c7b8c6bb67a9bcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4959136DEA049E9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4959136dea049e9a(regime);
                    bencher.iter(|| rust_4959136dea049e9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4959136DEA049E9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4959136dea049e9a(regime);
                    bencher.iter(|| reference_4959136dea049e9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E94BEB83A4C6386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e94beb83a4c6386(regime);
                    bencher.iter(|| rust_4e94beb83a4c6386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E94BEB83A4C6386.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e94beb83a4c6386(regime);
                    bencher.iter(|| reference_4e94beb83a4c6386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63A482AF13914250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63a482af13914250(regime);
                    bencher.iter(|| rust_63a482af13914250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63A482AF13914250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63a482af13914250(regime);
                    bencher.iter(|| reference_63a482af13914250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75949C69D6AF99DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75949c69d6af99df(regime);
                    bencher.iter(|| rust_75949c69d6af99df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75949C69D6AF99DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75949c69d6af99df(regime);
                    bencher.iter(|| reference_75949c69d6af99df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7880E14DCCA4E397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7880e14dcca4e397(regime);
                    bencher.iter(|| rust_7880e14dcca4e397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7880E14DCCA4E397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7880e14dcca4e397(regime);
                    bencher.iter(|| reference_7880e14dcca4e397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_826D40E42B993688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_826d40e42b993688(regime);
                    bencher.iter(|| rust_826d40e42b993688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_826D40E42B993688.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_826d40e42b993688(regime);
                    bencher.iter(|| reference_826d40e42b993688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D8E75DC547D28FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d8e75dc547d28ff(regime);
                    bencher.iter(|| rust_8d8e75dc547d28ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D8E75DC547D28FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d8e75dc547d28ff(regime);
                    bencher.iter(|| reference_8d8e75dc547d28ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D98B5DC5485EA44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d98b5dc5485ea44(regime);
                    bencher.iter(|| rust_8d98b5dc5485ea44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D98B5DC5485EA44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d98b5dc5485ea44(regime);
                    bencher.iter(|| reference_8d98b5dc5485ea44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F7D5279280F89B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f7d5279280f89b5(regime);
                    bencher.iter(|| rust_8f7d5279280f89b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F7D5279280F89B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f7d5279280f89b5(regime);
                    bencher.iter(|| reference_8f7d5279280f89b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9748A2CFDC026A7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9748a2cfdc026a7b(regime);
                    bencher.iter(|| rust_9748a2cfdc026a7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9748A2CFDC026A7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9748a2cfdc026a7b(regime);
                    bencher.iter(|| reference_9748a2cfdc026a7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97AA36878340C22F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97aa36878340c22f(regime);
                    bencher.iter(|| rust_97aa36878340c22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97AA36878340C22F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97aa36878340c22f(regime);
                    bencher.iter(|| reference_97aa36878340c22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7CB8987F109D00D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7cb8987f109d00d(regime);
                    bencher.iter(|| rust_a7cb8987f109d00d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7CB8987F109D00D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7cb8987f109d00d(regime);
                    bencher.iter(|| reference_a7cb8987f109d00d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A963827A8EE9BCB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a963827a8ee9bcb9(regime);
                    bencher.iter(|| rust_a963827a8ee9bcb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A963827A8EE9BCB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a963827a8ee9bcb9(regime);
                    bencher.iter(|| reference_a963827a8ee9bcb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF63A34C86018BB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af63a34c86018bb1(regime);
                    bencher.iter(|| rust_af63a34c86018bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF63A34C86018BB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af63a34c86018bb1(regime);
                    bencher.iter(|| reference_af63a34c86018bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B239E0E185E5F068.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b239e0e185e5f068(regime);
                    bencher.iter(|| rust_b239e0e185e5f068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B239E0E185E5F068.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b239e0e185e5f068(regime);
                    bencher.iter(|| reference_b239e0e185e5f068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA0B966794F4F97E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba0b966794f4f97e(regime);
                    bencher.iter(|| rust_ba0b966794f4f97e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA0B966794F4F97E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba0b966794f4f97e(regime);
                    bencher.iter(|| reference_ba0b966794f4f97e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2B707CD4239E7DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2b707cd4239e7dd(regime);
                    bencher.iter(|| rust_c2b707cd4239e7dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2B707CD4239E7DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2b707cd4239e7dd(regime);
                    bencher.iter(|| reference_c2b707cd4239e7dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C512A7A079DC7CE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c512a7a079dc7ce8(regime);
                    bencher.iter(|| rust_c512a7a079dc7ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C512A7A079DC7CE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c512a7a079dc7ce8(regime);
                    bencher.iter(|| reference_c512a7a079dc7ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7C115701E1F2603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7c115701e1f2603(regime);
                    bencher.iter(|| rust_c7c115701e1f2603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7C115701E1F2603.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7c115701e1f2603(regime);
                    bencher.iter(|| reference_c7c115701e1f2603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1C111A61D301C7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1c111a61d301c7e(regime);
                    bencher.iter(|| rust_d1c111a61d301c7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1C111A61D301C7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1c111a61d301c7e(regime);
                    bencher.iter(|| reference_d1c111a61d301c7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2BDFB8C821AADFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2bdfb8c821aadfa(regime);
                    bencher.iter(|| rust_d2bdfb8c821aadfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2BDFB8C821AADFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2bdfb8c821aadfa(regime);
                    bencher.iter(|| reference_d2bdfb8c821aadfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6DBEF55502A8646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6dbef55502a8646(regime);
                    bencher.iter(|| native_d6dbef55502a8646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6DBEF55502A8646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6dbef55502a8646(regime);
                    bencher.iter(|| rust_d6dbef55502a8646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6DBEF55502A8646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6dbef55502a8646(regime);
                    bencher.iter(|| reference_d6dbef55502a8646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E42C47F79203529F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e42c47f79203529f(regime);
                    bencher.iter(|| rust_e42c47f79203529f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E42C47F79203529F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e42c47f79203529f(regime);
                    bencher.iter(|| reference_e42c47f79203529f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1174856B7C1A5732 , REFERENCE_1174856B7C1A5732 , RUST_15AA2A54ADB36EDF , REFERENCE_15AA2A54ADB36EDF , RUST_1AD25A32608BD4C2 , REFERENCE_1AD25A32608BD4C2 , RUST_24F81CB230CDA5E4 , REFERENCE_24F81CB230CDA5E4 , RUST_2DEF76CDA7B53012 , REFERENCE_2DEF76CDA7B53012 , RUST_34D4F630E94EF194 , REFERENCE_34D4F630E94EF194 , RUST_3AFC99F6EE35AF37 , REFERENCE_3AFC99F6EE35AF37 , RUST_3B62754907622E84 , REFERENCE_3B62754907622E84 , RUST_3C7B8C6BB67A9BCD , REFERENCE_3C7B8C6BB67A9BCD , RUST_4959136DEA049E9A , REFERENCE_4959136DEA049E9A , RUST_4E94BEB83A4C6386 , REFERENCE_4E94BEB83A4C6386 , RUST_63A482AF13914250 , REFERENCE_63A482AF13914250 , RUST_75949C69D6AF99DF , REFERENCE_75949C69D6AF99DF , RUST_7880E14DCCA4E397 , REFERENCE_7880E14DCCA4E397 , RUST_826D40E42B993688 , REFERENCE_826D40E42B993688 , RUST_8D8E75DC547D28FF , REFERENCE_8D8E75DC547D28FF , RUST_8D98B5DC5485EA44 , REFERENCE_8D98B5DC5485EA44 , RUST_8F7D5279280F89B5 , REFERENCE_8F7D5279280F89B5 , RUST_9748A2CFDC026A7B , REFERENCE_9748A2CFDC026A7B , RUST_97AA36878340C22F , REFERENCE_97AA36878340C22F , RUST_A7CB8987F109D00D , REFERENCE_A7CB8987F109D00D , RUST_A963827A8EE9BCB9 , REFERENCE_A963827A8EE9BCB9 , RUST_AF63A34C86018BB1 , REFERENCE_AF63A34C86018BB1 , RUST_B239E0E185E5F068 , REFERENCE_B239E0E185E5F068 , RUST_BA0B966794F4F97E , REFERENCE_BA0B966794F4F97E , RUST_C2B707CD4239E7DD , REFERENCE_C2B707CD4239E7DD , RUST_C512A7A079DC7CE8 , REFERENCE_C512A7A079DC7CE8 , RUST_C7C115701E1F2603 , REFERENCE_C7C115701E1F2603 , RUST_D1C111A61D301C7E , REFERENCE_D1C111A61D301C7E , RUST_D2BDFB8C821AADFA , REFERENCE_D2BDFB8C821AADFA , NATIVE_D6DBEF55502A8646 , RUST_D6DBEF55502A8646 , REFERENCE_D6DBEF55502A8646 , RUST_E42C47F79203529F , REFERENCE_E42C47F79203529F] , } , } ,);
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
