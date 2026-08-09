//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_010";
regexity::regex!(Native0, "-m\\s+\"gpt-", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "-m\\s+\"gpt-", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "if err := \\w+\\.", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "if err := \\w+\\.", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Deployment .+ is \"running\"", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Deployment .+ is \"running\"", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "/home/[^/\\s]+/", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "/home/[^/\\s]+/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "memory limit \\(\\d+\\) below current usage",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "memory limit \\(\\d+\\) below current usage",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\$\\d+\\$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\$\\d+\\$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ":[-+\\w]+:", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ":[-+\\w]+:", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "/api/v1/repositories/[^/]+/apps", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "/api/v1/repositories/[^/]+/apps", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "exit status \\d+ - ", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "exit status \\d+ - ", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\{[^}]+\\}", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\{[^}]+\\}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "__OC_I18N_\\d+__", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "__OC_I18N_\\d+__", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Error: image .+ not found", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Error: image .+ not found", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "/Users/[^/\\s]+/", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "/Users/[^/\\s]+/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "--model\\s+\"gpt-", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "--model\\s+\"gpt-", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "<input[^>]+name=\"", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "<input[^>]+name=\"", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "SELECT count\\(1\\) FROM \\[\\d+ AS t\\]@\\[2\\]",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "SELECT count\\(1\\) FROM \\[\\d+ AS t\\]@\\[2\\]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "`[^`]+`", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "`[^`]+`", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "field\\.\\w+\\(\"", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "field\\.\\w+\\(\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.\\d+\\.g[0-9a-f]+", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.\\d+\\.g[0-9a-f]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "projects/.+/machineTypes/.+", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "projects/.+/machineTypes/.+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "/api/v1/repositories/[^/]+/apps/[^/]+",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "/api/v1/repositories/[^/]+/apps/[^/]+",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "common_params_fit_impl:\\s+-\\s+.+:\\s+\\d+\\s+layers\\s+\\(\\s*(\\d+)\\s+overflowing\\)",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "common_params_fit_impl:\\s+-\\s+.+:\\s+\\d+\\s+layers\\s+\\(\\s*(\\d+)\\s+overflowing\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "https://github\\.com/[^/]+/[^/]+/(.+)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "https://github\\.com/[^/]+/[^/]+/(.+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "<meta\\s+property=\"og:image\"\\s+content=\"([^\"]+)\"",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "<meta\\s+property=\"og:image\"\\s+content=\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "v\\d+\\.\\d+\\.\\d+", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "v\\d+\\.\\d+\\.\\d+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "codex\\s+config\\s+get\\s+model", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "codex\\s+config\\s+get\\s+model", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "Pages\\s+stored\\s+in\\s+compressor:\\s*(\\d+)\\.",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "Pages\\s+stored\\s+in\\s+compressor:\\s*(\\d+)\\.",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "File-backed\\s+pages:\\s*(\\d+)\\.", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "File-backed\\s+pages:\\s*(\\d+)\\.", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "PASSWORD\\s+'[^']*'", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "PASSWORD\\s+'[^']*'", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Summarizing [\\d]+ Failures?:", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Summarizing [\\d]+ Failures?:", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "= +(.+)%", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "= +(.+)%", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "Schema: +(.*?) +Last_errno:", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "Schema: +(.*?) +Last_errno:", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16156usize,
        id: "13d9ef61671836b3",
        pattern: "-m\\s+\"gpt-",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/cli-printing-press/blob/691921b6da5eceb76c4ba032706300b9901fd2b1/internal/cli/codex_model_invariant_test.go#L39",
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
        index: 16168usize,
        id: "337e4a37ca203862",
        pattern: "if err := \\w+\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/Momento/blob/201c1eaca1c096432638c9de5a36990437562402/internal/httpapi/row_error_guard_test.go#L46",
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
        index: 16354usize,
        id: "33dc6c0e7617c60e",
        pattern: "Deployment .+ is \"running\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/872d430669c554bcca44e6a98e0b03beff545942/command/job_restart_test.go#L1127",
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
        index: 16113usize,
        id: "4281ccbfe79320ba",
        pattern: "/home/[^/\\s]+/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L37",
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
        index: 16084usize,
        id: "4933e9f17dd6f8ec",
        pattern: "memory limit \\(\\d+\\) below current usage",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kplane-dev/kubernetes/blob/360a88f3ed5fe225812e5fd827c567b2ae52e3d2/test/e2e/common/node/pod_resize.go#L689",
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
        index: 15758usize,
        id: "518b6215fd410bf2",
        pattern: "\\$\\d+\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gorm/gorm/blob/1d6ce99528060be18a42be09aca8d39efcb47f28/logger/sql.go#L35",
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
        index: 3726usize,
        id: "5427bcc85a4c07ef",
        pattern: ":[-+\\w]+:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 3619usize,
        id: "54d1032f12bdd15f",
        pattern: "/api/v1/repositories/[^/]+/apps",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 13254usize,
        id: "598345f2b432c8ed",
        pattern: "exit status \\d+ - ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/mirror/mirror_push.go",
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
        index: 15991usize,
        id: "5c0de2c9d00cd9df",
        pattern: "\\{[^}]+\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Usefused/engine/blob/f6a4071f4fea2f7e1dd09a578eac7ab7888c499c/cmd/engine/cmd/control_route_policy_test.go#L108",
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
        index: 15616usize,
        id: "5f54bcb330762e7e",
        pattern: "__OC_I18N_\\d+__",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L15",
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
        index: 4824usize,
        id: "65fa917f43783cbe",
        pattern: "Error: image .+ not found",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/drivers/docker/coordinator.go",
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
        index: 16112usize,
        id: "6a49058982f3ed9b",
        pattern: "/Users/[^/\\s]+/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L36",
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
        index: 16157usize,
        id: "a59fe1ad466a5948",
        pattern: "--model\\s+\"gpt-",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/cli-printing-press/blob/691921b6da5eceb76c4ba032706300b9901fd2b1/internal/cli/codex_model_invariant_test.go#L43",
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
        index: 16711usize,
        id: "b0e113691edb29fa",
        pattern: "<input[^>]+name=\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Kuadrant/mcp-gateway/blob/75fde9b63b3ee24b51caa6147537b73767e80615/tests/e2e/raw_mcp_http.go#L452",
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
        index: 16509usize,
        id: "d1ed7e7342dd54dd",
        pattern: "SELECT count\\(1\\) FROM \\[\\d+ AS t\\]@\\[2\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/sql/backfill_protected_timestamp_test.go#L56",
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
        index: 15612usize,
        id: "f72090f9f15f9c36",
        pattern: "`[^`]+`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L11",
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
        index: 16463usize,
        id: "f7b2d7ce6d8657f1",
        pattern: "field\\.\\w+\\(\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/theopenlane/core/blob/c53c07b8c7181ed0fffb9f339e39e35b881a7e2e/internal/ent/generate/entdrop/main.go#L172",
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
        index: 6705usize,
        id: "1e13e7b6fd27f28a",
        pattern: "\\.\\d+\\.g[0-9a-f]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/build/parse.go",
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
        index: 13667usize,
        id: "292c59ca06bc90b4",
        pattern: "projects/.+/machineTypes/.+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_gce.go",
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
        index: 3620usize,
        id: "eda7f302577bdd0e",
        pattern: "/api/v1/repositories/[^/]+/apps/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 15733usize,
        id: "a7dc87b447a01da1",
        pattern: "common_params_fit_impl:\\s+-\\s+.+:\\s+\\d+\\s+layers\\s+\\(\\s*(\\d+)\\s+overflowing\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/llm/llama_server.go#L2741",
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
        index: 13400usize,
        id: "f165cd7a18f7e57f",
        pattern: "https://github\\.com/[^/]+/[^/]+/(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/attestation/verify/verify.go",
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
        index: 16679usize,
        id: "9564cf6c69412c59",
        pattern: "<meta\\s+property=\"og:image\"\\s+content=\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/samuelxdeason/blush/blob/8519737c5c1fa007f7959065ede482f82805380e/internal/core/media.go#L15",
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
        index: 13874usize,
        id: "bd4bd6e96edc1ae0",
        pattern: "v\\d+\\.\\d+\\.\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/cmd/golangci-lint/main.go",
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
        index: 16159usize,
        id: "5efc33fd993907a9",
        pattern: "codex\\s+config\\s+get\\s+model",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/cli-printing-press/blob/691921b6da5eceb76c4ba032706300b9901fd2b1/internal/cli/codex_model_invariant_test.go#L51",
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
        index: 16325usize,
        id: "da36be7ae2afb237",
        pattern: "Pages\\s+stored\\s+in\\s+compressor:\\s*(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1307",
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
        index: 16324usize,
        id: "ff62b545a5642d09",
        pattern: "File-backed\\s+pages:\\s*(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1306",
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
        index: 16198usize,
        id: "e2f141a593b5cc25",
        pattern: "PASSWORD\\s+'[^']*'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rilldata/rill/blob/6b5ceb340b7ef6fee9441c0f08c376df79d82f80/runtime/drivers/clickhouse/dialect.go#L14",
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
        index: 16701usize,
        id: "da8f98e4a4fb609a",
        pattern: "Summarizing [\\d]+ Failures?:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L190",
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
        index: 4485usize,
        id: "63f65003d004fd76",
        pattern: "= +(.+)%",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mdstat/mdstat.go",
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
        index: 16564usize,
        id: "854010f25897672d",
        pattern: "Schema: +(.*?) +Last_errno:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L26",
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
    fn setup_rust_13d9ef61671836b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13D9EF61671836B3,
        GROUP_NAME,
        "count_rust_m_s_gpt_13d9ef61671836b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13d9ef61671836b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13d9ef61671836b3)]
    fn rust_13d9ef61671836b3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13d9ef61671836b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13d9ef61671836b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13D9EF61671836B3,
        GROUP_NAME,
        "count_rust_m_s_gpt_13d9ef61671836b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13d9ef61671836b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13d9ef61671836b3)]
    fn reference_13d9ef61671836b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13d9ef61671836b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_337e4a37ca203862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_337E4A37CA203862,
        GROUP_NAME,
        "count_rust_if_err_w_337e4a37ca203862"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::space_run(args = (8usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::alternating(args = (10usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_337e4a37ca203862)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_337e4a37ca203862)]
    fn rust_337e4a37ca203862(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_337e4a37ca203862"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_337e4a37ca203862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_337E4A37CA203862,
        GROUP_NAME,
        "count_rust_if_err_w_337e4a37ca203862"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_337e4a37ca203862)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_337e4a37ca203862)]
    fn reference_337e4a37ca203862(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_337e4a37ca203862"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33dc6c0e7617c60e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33DC6C0E7617C60E,
        GROUP_NAME,
        "count_rust_deployment_is_running_33dc6c0e7617c60e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33dc6c0e7617c60e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33dc6c0e7617c60e)]
    fn rust_33dc6c0e7617c60e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33dc6c0e7617c60e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33dc6c0e7617c60e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33DC6C0E7617C60E,
        GROUP_NAME,
        "count_rust_deployment_is_running_33dc6c0e7617c60e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33dc6c0e7617c60e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33dc6c0e7617c60e)]
    fn reference_33dc6c0e7617c60e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33dc6c0e7617c60e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4281ccbfe79320ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4281CCBFE79320BA,
        GROUP_NAME,
        "count_rust_home_s_4281ccbfe79320ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4281ccbfe79320ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4281ccbfe79320ba)]
    fn rust_4281ccbfe79320ba(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4281ccbfe79320ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4281ccbfe79320ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4281CCBFE79320BA,
        GROUP_NAME,
        "count_rust_home_s_4281ccbfe79320ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4281ccbfe79320ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4281ccbfe79320ba)]
    fn reference_4281ccbfe79320ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4281ccbfe79320ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4933e9f17dd6f8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4933E9F17DD6F8EC,
        GROUP_NAME,
        "count_rust_memory_limit_d_below_4933e9f17dd6f8ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4933e9f17dd6f8ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4933e9f17dd6f8ec)]
    fn rust_4933e9f17dd6f8ec(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4933e9f17dd6f8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4933e9f17dd6f8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4933E9F17DD6F8EC,
        GROUP_NAME,
        "count_rust_memory_limit_d_below_4933e9f17dd6f8ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4933e9f17dd6f8ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4933e9f17dd6f8ec)]
    fn reference_4933e9f17dd6f8ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4933e9f17dd6f8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_518b6215fd410bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_518B6215FD410BF2, GROUP_NAME, "count_rust_d_518b6215fd410bf2")]
    #[bench::empty(args = (0usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_518b6215fd410bf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_518b6215fd410bf2)]
    fn rust_518b6215fd410bf2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_518b6215fd410bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_518b6215fd410bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_518B6215FD410BF2,
        GROUP_NAME,
        "count_rust_d_518b6215fd410bf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_518b6215fd410bf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_518b6215fd410bf2)]
    fn reference_518b6215fd410bf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_518b6215fd410bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5427bcc85a4c07ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5427BCC85A4C07EF, GROUP_NAME, "count_rust_w_5427bcc85a4c07ef")]
    #[bench::empty(args = (0usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5427bcc85a4c07ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5427bcc85a4c07ef)]
    fn rust_5427bcc85a4c07ef(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5427bcc85a4c07ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5427bcc85a4c07ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5427BCC85A4C07EF,
        GROUP_NAME,
        "count_rust_w_5427bcc85a4c07ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5427bcc85a4c07ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5427bcc85a4c07ef)]
    fn reference_5427bcc85a4c07ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5427bcc85a4c07ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54d1032f12bdd15f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54D1032F12BDD15F,
        GROUP_NAME,
        "count_rust_api_v1_repositories_apps_54d1032f12bdd15f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54d1032f12bdd15f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54d1032f12bdd15f)]
    fn rust_54d1032f12bdd15f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54d1032f12bdd15f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54d1032f12bdd15f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54D1032F12BDD15F,
        GROUP_NAME,
        "count_rust_api_v1_repositories_apps_54d1032f12bdd15f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54d1032f12bdd15f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54d1032f12bdd15f)]
    fn reference_54d1032f12bdd15f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54d1032f12bdd15f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_598345f2b432c8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_598345F2B432C8ED,
        GROUP_NAME,
        "count_rust_exit_status_d_598345f2b432c8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_598345f2b432c8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_598345f2b432c8ed)]
    fn rust_598345f2b432c8ed(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_598345f2b432c8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_598345f2b432c8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_598345F2B432C8ED,
        GROUP_NAME,
        "count_rust_exit_status_d_598345f2b432c8ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_598345f2b432c8ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_598345f2b432c8ed)]
    fn reference_598345f2b432c8ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_598345f2b432c8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c0de2c9d00cd9df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C0DE2C9D00CD9DF,
        GROUP_NAME,
        "count_rust_pattern_5c0de2c9d00cd9df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c0de2c9d00cd9df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c0de2c9d00cd9df)]
    fn rust_5c0de2c9d00cd9df(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c0de2c9d00cd9df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c0de2c9d00cd9df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C0DE2C9D00CD9DF,
        GROUP_NAME,
        "count_rust_pattern_5c0de2c9d00cd9df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c0de2c9d00cd9df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c0de2c9d00cd9df)]
    fn reference_5c0de2c9d00cd9df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c0de2c9d00cd9df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f54bcb330762e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F54BCB330762E7E,
        GROUP_NAME,
        "count_rust_oc_i18n_d_5f54bcb330762e7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f54bcb330762e7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f54bcb330762e7e)]
    fn rust_5f54bcb330762e7e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f54bcb330762e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f54bcb330762e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F54BCB330762E7E,
        GROUP_NAME,
        "count_rust_oc_i18n_d_5f54bcb330762e7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f54bcb330762e7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f54bcb330762e7e)]
    fn reference_5f54bcb330762e7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f54bcb330762e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65fa917f43783cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65FA917F43783CBE,
        GROUP_NAME,
        "count_rust_error_image_not_found_65fa917f43783cbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65fa917f43783cbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65fa917f43783cbe)]
    fn rust_65fa917f43783cbe(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65fa917f43783cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65fa917f43783cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65FA917F43783CBE,
        GROUP_NAME,
        "count_rust_error_image_not_found_65fa917f43783cbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65fa917f43783cbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65fa917f43783cbe)]
    fn reference_65fa917f43783cbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65fa917f43783cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a49058982f3ed9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A49058982F3ED9B,
        GROUP_NAME,
        "count_rust_users_s_6a49058982f3ed9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a49058982f3ed9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a49058982f3ed9b)]
    fn rust_6a49058982f3ed9b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a49058982f3ed9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a49058982f3ed9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A49058982F3ED9B,
        GROUP_NAME,
        "count_rust_users_s_6a49058982f3ed9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a49058982f3ed9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a49058982f3ed9b)]
    fn reference_6a49058982f3ed9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a49058982f3ed9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a59fe1ad466a5948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A59FE1AD466A5948,
        GROUP_NAME,
        "count_rust_model_s_gpt_a59fe1ad466a5948"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a59fe1ad466a5948)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a59fe1ad466a5948)]
    fn rust_a59fe1ad466a5948(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a59fe1ad466a5948"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a59fe1ad466a5948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A59FE1AD466A5948,
        GROUP_NAME,
        "count_rust_model_s_gpt_a59fe1ad466a5948"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a59fe1ad466a5948)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a59fe1ad466a5948)]
    fn reference_a59fe1ad466a5948(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a59fe1ad466a5948"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0e113691edb29fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0E113691EDB29FA,
        GROUP_NAME,
        "count_rust_input_name_b0e113691edb29fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0e113691edb29fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0e113691edb29fa)]
    fn rust_b0e113691edb29fa(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0e113691edb29fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0e113691edb29fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0E113691EDB29FA,
        GROUP_NAME,
        "count_rust_input_name_b0e113691edb29fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0e113691edb29fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0e113691edb29fa)]
    fn reference_b0e113691edb29fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0e113691edb29fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1ed7e7342dd54dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1ED7E7342DD54DD,
        GROUP_NAME,
        "count_rust_select_count_1_from_d1ed7e7342dd54dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1ed7e7342dd54dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1ed7e7342dd54dd)]
    fn rust_d1ed7e7342dd54dd(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1ed7e7342dd54dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1ed7e7342dd54dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1ED7E7342DD54DD,
        GROUP_NAME,
        "count_rust_select_count_1_from_d1ed7e7342dd54dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1ed7e7342dd54dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1ed7e7342dd54dd)]
    fn reference_d1ed7e7342dd54dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1ed7e7342dd54dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f72090f9f15f9c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F72090F9F15F9C36,
        GROUP_NAME,
        "count_rust_pattern_f72090f9f15f9c36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f72090f9f15f9c36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f72090f9f15f9c36)]
    fn rust_f72090f9f15f9c36(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f72090f9f15f9c36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f72090f9f15f9c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F72090F9F15F9C36,
        GROUP_NAME,
        "count_rust_pattern_f72090f9f15f9c36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f72090f9f15f9c36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f72090f9f15f9c36)]
    fn reference_f72090f9f15f9c36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f72090f9f15f9c36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b2d7ce6d8657f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B2D7CE6D8657F1,
        GROUP_NAME,
        "count_rust_field_w_f7b2d7ce6d8657f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b2d7ce6d8657f1)]
    fn rust_f7b2d7ce6d8657f1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b2d7ce6d8657f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b2d7ce6d8657f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B2D7CE6D8657F1,
        GROUP_NAME,
        "count_rust_field_w_f7b2d7ce6d8657f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b2d7ce6d8657f1)]
    fn reference_f7b2d7ce6d8657f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b2d7ce6d8657f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e13e7b6fd27f28a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E13E7B6FD27F28A,
        GROUP_NAME,
        "count_rust_d_g_0_9a_1e13e7b6fd27f28a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e13e7b6fd27f28a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e13e7b6fd27f28a)]
    fn rust_1e13e7b6fd27f28a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e13e7b6fd27f28a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e13e7b6fd27f28a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E13E7B6FD27F28A,
        GROUP_NAME,
        "count_rust_d_g_0_9a_1e13e7b6fd27f28a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e13e7b6fd27f28a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e13e7b6fd27f28a)]
    fn reference_1e13e7b6fd27f28a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e13e7b6fd27f28a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_292c59ca06bc90b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_292C59CA06BC90B4,
        GROUP_NAME,
        "count_rust_projects_machinetypes_292c59ca06bc90b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_292c59ca06bc90b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_292c59ca06bc90b4)]
    fn rust_292c59ca06bc90b4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_292c59ca06bc90b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_292c59ca06bc90b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_292C59CA06BC90B4,
        GROUP_NAME,
        "count_rust_projects_machinetypes_292c59ca06bc90b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_292c59ca06bc90b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_292c59ca06bc90b4)]
    fn reference_292c59ca06bc90b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_292c59ca06bc90b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eda7f302577bdd0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDA7F302577BDD0E,
        GROUP_NAME,
        "count_rust_api_v1_repositories_apps_eda7f302577bdd0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eda7f302577bdd0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eda7f302577bdd0e)]
    fn rust_eda7f302577bdd0e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eda7f302577bdd0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eda7f302577bdd0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDA7F302577BDD0E,
        GROUP_NAME,
        "count_rust_api_v1_repositories_apps_eda7f302577bdd0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eda7f302577bdd0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eda7f302577bdd0e)]
    fn reference_eda7f302577bdd0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eda7f302577bdd0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7dc87b447a01da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7DC87B447A01DA1,
        GROUP_NAME,
        "count_rust_common_params_fit_impl_a7dc87b447a01da1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7dc87b447a01da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7dc87b447a01da1)]
    fn rust_a7dc87b447a01da1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7dc87b447a01da1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7dc87b447a01da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7DC87B447A01DA1,
        GROUP_NAME,
        "count_rust_common_params_fit_impl_a7dc87b447a01da1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7dc87b447a01da1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7dc87b447a01da1)]
    fn reference_a7dc87b447a01da1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7dc87b447a01da1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f165cd7a18f7e57f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F165CD7A18F7E57F,
        GROUP_NAME,
        "count_rust_https_github_com_f165cd7a18f7e57f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f165cd7a18f7e57f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f165cd7a18f7e57f)]
    fn rust_f165cd7a18f7e57f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f165cd7a18f7e57f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f165cd7a18f7e57f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F165CD7A18F7E57F,
        GROUP_NAME,
        "count_rust_https_github_com_f165cd7a18f7e57f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f165cd7a18f7e57f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f165cd7a18f7e57f)]
    fn reference_f165cd7a18f7e57f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f165cd7a18f7e57f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9564cf6c69412c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9564CF6C69412C59,
        GROUP_NAME,
        "count_rust_meta_s_property_og_9564cf6c69412c59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9564cf6c69412c59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9564cf6c69412c59)]
    fn rust_9564cf6c69412c59(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9564cf6c69412c59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9564cf6c69412c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9564CF6C69412C59,
        GROUP_NAME,
        "count_rust_meta_s_property_og_9564cf6c69412c59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9564cf6c69412c59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9564cf6c69412c59)]
    fn reference_9564cf6c69412c59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9564cf6c69412c59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd4bd6e96edc1ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD4BD6E96EDC1AE0,
        GROUP_NAME,
        "count_rust_v_d_d_d_bd4bd6e96edc1ae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd4bd6e96edc1ae0)]
    fn rust_bd4bd6e96edc1ae0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd4bd6e96edc1ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd4bd6e96edc1ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD4BD6E96EDC1AE0,
        GROUP_NAME,
        "count_rust_v_d_d_d_bd4bd6e96edc1ae0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd4bd6e96edc1ae0)]
    fn reference_bd4bd6e96edc1ae0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd4bd6e96edc1ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5efc33fd993907a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EFC33FD993907A9,
        GROUP_NAME,
        "count_rust_codex_s_config_s_5efc33fd993907a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5efc33fd993907a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5efc33fd993907a9)]
    fn rust_5efc33fd993907a9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5efc33fd993907a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5efc33fd993907a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EFC33FD993907A9,
        GROUP_NAME,
        "count_rust_codex_s_config_s_5efc33fd993907a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5efc33fd993907a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5efc33fd993907a9)]
    fn reference_5efc33fd993907a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5efc33fd993907a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da36be7ae2afb237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA36BE7AE2AFB237,
        GROUP_NAME,
        "count_rust_pages_s_stored_s_da36be7ae2afb237"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da36be7ae2afb237)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da36be7ae2afb237)]
    fn rust_da36be7ae2afb237(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da36be7ae2afb237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da36be7ae2afb237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA36BE7AE2AFB237,
        GROUP_NAME,
        "count_rust_pages_s_stored_s_da36be7ae2afb237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da36be7ae2afb237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da36be7ae2afb237)]
    fn reference_da36be7ae2afb237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da36be7ae2afb237"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff62b545a5642d09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF62B545A5642D09,
        GROUP_NAME,
        "count_rust_file_backed_s_pages_ff62b545a5642d09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff62b545a5642d09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff62b545a5642d09)]
    fn rust_ff62b545a5642d09(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff62b545a5642d09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff62b545a5642d09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF62B545A5642D09,
        GROUP_NAME,
        "count_rust_file_backed_s_pages_ff62b545a5642d09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff62b545a5642d09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff62b545a5642d09)]
    fn reference_ff62b545a5642d09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff62b545a5642d09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f141a593b5cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2F141A593B5CC25,
        GROUP_NAME,
        "count_rust_password_s_e2f141a593b5cc25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f141a593b5cc25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f141a593b5cc25)]
    fn rust_e2f141a593b5cc25(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f141a593b5cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f141a593b5cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F141A593B5CC25,
        GROUP_NAME,
        "count_rust_password_s_e2f141a593b5cc25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f141a593b5cc25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f141a593b5cc25)]
    fn reference_e2f141a593b5cc25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f141a593b5cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da8f98e4a4fb609a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA8F98E4A4FB609A,
        GROUP_NAME,
        "count_rust_summarizing_d_failures_da8f98e4a4fb609a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da8f98e4a4fb609a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da8f98e4a4fb609a)]
    fn rust_da8f98e4a4fb609a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da8f98e4a4fb609a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da8f98e4a4fb609a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA8F98E4A4FB609A,
        GROUP_NAME,
        "count_rust_summarizing_d_failures_da8f98e4a4fb609a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da8f98e4a4fb609a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da8f98e4a4fb609a)]
    fn reference_da8f98e4a4fb609a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da8f98e4a4fb609a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63f65003d004fd76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63F65003D004FD76,
        GROUP_NAME,
        "count_rust_pattern_63f65003d004fd76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63f65003d004fd76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63f65003d004fd76)]
    fn rust_63f65003d004fd76(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63f65003d004fd76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63f65003d004fd76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63F65003D004FD76,
        GROUP_NAME,
        "count_rust_pattern_63f65003d004fd76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63f65003d004fd76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63f65003d004fd76)]
    fn reference_63f65003d004fd76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63f65003d004fd76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_854010f25897672d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_854010F25897672D,
        GROUP_NAME,
        "count_rust_schema_last_errno_854010f25897672d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_854010f25897672d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_854010f25897672d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_854010f25897672d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_854010f25897672d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_854010f25897672d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_854010f25897672d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_854010f25897672d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_854010f25897672d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_854010f25897672d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_854010f25897672d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_854010f25897672d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_854010f25897672d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_854010f25897672d)]
    fn rust_854010f25897672d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_854010f25897672d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_854010f25897672d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_854010F25897672D,
        GROUP_NAME,
        "count_rust_schema_last_errno_854010f25897672d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_854010f25897672d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_854010f25897672d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_854010f25897672d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_854010f25897672d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_854010f25897672d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_854010f25897672d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_854010f25897672d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_854010f25897672d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_854010f25897672d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_854010f25897672d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_854010f25897672d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_854010f25897672d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_854010f25897672d)]
    fn reference_854010f25897672d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_854010f25897672d"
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
                criterion::BenchmarkId::new(RUST_13D9EF61671836B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13d9ef61671836b3(regime);
                    bencher.iter(|| rust_13d9ef61671836b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13D9EF61671836B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13d9ef61671836b3(regime);
                    bencher.iter(|| reference_13d9ef61671836b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_337E4A37CA203862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_337e4a37ca203862(regime);
                    bencher.iter(|| rust_337e4a37ca203862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_337E4A37CA203862.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_337e4a37ca203862(regime);
                    bencher.iter(|| reference_337e4a37ca203862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33DC6C0E7617C60E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33dc6c0e7617c60e(regime);
                    bencher.iter(|| rust_33dc6c0e7617c60e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33DC6C0E7617C60E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33dc6c0e7617c60e(regime);
                    bencher.iter(|| reference_33dc6c0e7617c60e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4281CCBFE79320BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4281ccbfe79320ba(regime);
                    bencher.iter(|| rust_4281ccbfe79320ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4281CCBFE79320BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4281ccbfe79320ba(regime);
                    bencher.iter(|| reference_4281ccbfe79320ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4933E9F17DD6F8EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4933e9f17dd6f8ec(regime);
                    bencher.iter(|| rust_4933e9f17dd6f8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4933E9F17DD6F8EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4933e9f17dd6f8ec(regime);
                    bencher.iter(|| reference_4933e9f17dd6f8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_518B6215FD410BF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_518b6215fd410bf2(regime);
                    bencher.iter(|| rust_518b6215fd410bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_518B6215FD410BF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_518b6215fd410bf2(regime);
                    bencher.iter(|| reference_518b6215fd410bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5427BCC85A4C07EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5427bcc85a4c07ef(regime);
                    bencher.iter(|| rust_5427bcc85a4c07ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5427BCC85A4C07EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5427bcc85a4c07ef(regime);
                    bencher.iter(|| reference_5427bcc85a4c07ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54D1032F12BDD15F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54d1032f12bdd15f(regime);
                    bencher.iter(|| rust_54d1032f12bdd15f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54D1032F12BDD15F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54d1032f12bdd15f(regime);
                    bencher.iter(|| reference_54d1032f12bdd15f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_598345F2B432C8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_598345f2b432c8ed(regime);
                    bencher.iter(|| rust_598345f2b432c8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_598345F2B432C8ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_598345f2b432c8ed(regime);
                    bencher.iter(|| reference_598345f2b432c8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C0DE2C9D00CD9DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c0de2c9d00cd9df(regime);
                    bencher.iter(|| rust_5c0de2c9d00cd9df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C0DE2C9D00CD9DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c0de2c9d00cd9df(regime);
                    bencher.iter(|| reference_5c0de2c9d00cd9df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F54BCB330762E7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f54bcb330762e7e(regime);
                    bencher.iter(|| rust_5f54bcb330762e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F54BCB330762E7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f54bcb330762e7e(regime);
                    bencher.iter(|| reference_5f54bcb330762e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65FA917F43783CBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65fa917f43783cbe(regime);
                    bencher.iter(|| rust_65fa917f43783cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65FA917F43783CBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65fa917f43783cbe(regime);
                    bencher.iter(|| reference_65fa917f43783cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A49058982F3ED9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a49058982f3ed9b(regime);
                    bencher.iter(|| rust_6a49058982f3ed9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A49058982F3ED9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a49058982f3ed9b(regime);
                    bencher.iter(|| reference_6a49058982f3ed9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A59FE1AD466A5948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a59fe1ad466a5948(regime);
                    bencher.iter(|| rust_a59fe1ad466a5948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A59FE1AD466A5948.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a59fe1ad466a5948(regime);
                    bencher.iter(|| reference_a59fe1ad466a5948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0E113691EDB29FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0e113691edb29fa(regime);
                    bencher.iter(|| rust_b0e113691edb29fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0E113691EDB29FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0e113691edb29fa(regime);
                    bencher.iter(|| reference_b0e113691edb29fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1ED7E7342DD54DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1ed7e7342dd54dd(regime);
                    bencher.iter(|| rust_d1ed7e7342dd54dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1ED7E7342DD54DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1ed7e7342dd54dd(regime);
                    bencher.iter(|| reference_d1ed7e7342dd54dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F72090F9F15F9C36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f72090f9f15f9c36(regime);
                    bencher.iter(|| rust_f72090f9f15f9c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F72090F9F15F9C36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f72090f9f15f9c36(regime);
                    bencher.iter(|| reference_f72090f9f15f9c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B2D7CE6D8657F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b2d7ce6d8657f1(regime);
                    bencher.iter(|| rust_f7b2d7ce6d8657f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B2D7CE6D8657F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b2d7ce6d8657f1(regime);
                    bencher.iter(|| reference_f7b2d7ce6d8657f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E13E7B6FD27F28A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e13e7b6fd27f28a(regime);
                    bencher.iter(|| rust_1e13e7b6fd27f28a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E13E7B6FD27F28A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e13e7b6fd27f28a(regime);
                    bencher.iter(|| reference_1e13e7b6fd27f28a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_292C59CA06BC90B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_292c59ca06bc90b4(regime);
                    bencher.iter(|| rust_292c59ca06bc90b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_292C59CA06BC90B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_292c59ca06bc90b4(regime);
                    bencher.iter(|| reference_292c59ca06bc90b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDA7F302577BDD0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eda7f302577bdd0e(regime);
                    bencher.iter(|| rust_eda7f302577bdd0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDA7F302577BDD0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eda7f302577bdd0e(regime);
                    bencher.iter(|| reference_eda7f302577bdd0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7DC87B447A01DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7dc87b447a01da1(regime);
                    bencher.iter(|| rust_a7dc87b447a01da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7DC87B447A01DA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7dc87b447a01da1(regime);
                    bencher.iter(|| reference_a7dc87b447a01da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F165CD7A18F7E57F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f165cd7a18f7e57f(regime);
                    bencher.iter(|| rust_f165cd7a18f7e57f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F165CD7A18F7E57F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f165cd7a18f7e57f(regime);
                    bencher.iter(|| reference_f165cd7a18f7e57f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9564CF6C69412C59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9564cf6c69412c59(regime);
                    bencher.iter(|| rust_9564cf6c69412c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9564CF6C69412C59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9564cf6c69412c59(regime);
                    bencher.iter(|| reference_9564cf6c69412c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD4BD6E96EDC1AE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd4bd6e96edc1ae0(regime);
                    bencher.iter(|| rust_bd4bd6e96edc1ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD4BD6E96EDC1AE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd4bd6e96edc1ae0(regime);
                    bencher.iter(|| reference_bd4bd6e96edc1ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EFC33FD993907A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5efc33fd993907a9(regime);
                    bencher.iter(|| rust_5efc33fd993907a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EFC33FD993907A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5efc33fd993907a9(regime);
                    bencher.iter(|| reference_5efc33fd993907a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA36BE7AE2AFB237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da36be7ae2afb237(regime);
                    bencher.iter(|| rust_da36be7ae2afb237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA36BE7AE2AFB237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da36be7ae2afb237(regime);
                    bencher.iter(|| reference_da36be7ae2afb237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF62B545A5642D09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff62b545a5642d09(regime);
                    bencher.iter(|| rust_ff62b545a5642d09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF62B545A5642D09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff62b545a5642d09(regime);
                    bencher.iter(|| reference_ff62b545a5642d09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F141A593B5CC25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f141a593b5cc25(regime);
                    bencher.iter(|| rust_e2f141a593b5cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F141A593B5CC25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f141a593b5cc25(regime);
                    bencher.iter(|| reference_e2f141a593b5cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA8F98E4A4FB609A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da8f98e4a4fb609a(regime);
                    bencher.iter(|| rust_da8f98e4a4fb609a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA8F98E4A4FB609A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da8f98e4a4fb609a(regime);
                    bencher.iter(|| reference_da8f98e4a4fb609a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63F65003D004FD76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63f65003d004fd76(regime);
                    bencher.iter(|| rust_63f65003d004fd76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63F65003D004FD76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63f65003d004fd76(regime);
                    bencher.iter(|| reference_63f65003d004fd76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_854010F25897672D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_854010f25897672d(regime);
                    bencher.iter(|| rust_854010f25897672d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_854010F25897672D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_854010f25897672d(regime);
                    bencher.iter(|| reference_854010f25897672d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_13D9EF61671836B3 , REFERENCE_13D9EF61671836B3 , RUST_337E4A37CA203862 , REFERENCE_337E4A37CA203862 , RUST_33DC6C0E7617C60E , REFERENCE_33DC6C0E7617C60E , RUST_4281CCBFE79320BA , REFERENCE_4281CCBFE79320BA , RUST_4933E9F17DD6F8EC , REFERENCE_4933E9F17DD6F8EC , RUST_518B6215FD410BF2 , REFERENCE_518B6215FD410BF2 , RUST_5427BCC85A4C07EF , REFERENCE_5427BCC85A4C07EF , RUST_54D1032F12BDD15F , REFERENCE_54D1032F12BDD15F , RUST_598345F2B432C8ED , REFERENCE_598345F2B432C8ED , RUST_5C0DE2C9D00CD9DF , REFERENCE_5C0DE2C9D00CD9DF , RUST_5F54BCB330762E7E , REFERENCE_5F54BCB330762E7E , RUST_65FA917F43783CBE , REFERENCE_65FA917F43783CBE , RUST_6A49058982F3ED9B , REFERENCE_6A49058982F3ED9B , RUST_A59FE1AD466A5948 , REFERENCE_A59FE1AD466A5948 , RUST_B0E113691EDB29FA , REFERENCE_B0E113691EDB29FA , RUST_D1ED7E7342DD54DD , REFERENCE_D1ED7E7342DD54DD , RUST_F72090F9F15F9C36 , REFERENCE_F72090F9F15F9C36 , RUST_F7B2D7CE6D8657F1 , REFERENCE_F7B2D7CE6D8657F1 , RUST_1E13E7B6FD27F28A , REFERENCE_1E13E7B6FD27F28A , RUST_292C59CA06BC90B4 , REFERENCE_292C59CA06BC90B4 , RUST_EDA7F302577BDD0E , REFERENCE_EDA7F302577BDD0E , RUST_A7DC87B447A01DA1 , REFERENCE_A7DC87B447A01DA1 , RUST_F165CD7A18F7E57F , REFERENCE_F165CD7A18F7E57F , RUST_9564CF6C69412C59 , REFERENCE_9564CF6C69412C59 , RUST_BD4BD6E96EDC1AE0 , REFERENCE_BD4BD6E96EDC1AE0 , RUST_5EFC33FD993907A9 , REFERENCE_5EFC33FD993907A9 , RUST_DA36BE7AE2AFB237 , REFERENCE_DA36BE7AE2AFB237 , RUST_FF62B545A5642D09 , REFERENCE_FF62B545A5642D09 , RUST_E2F141A593B5CC25 , REFERENCE_E2F141A593B5CC25 , RUST_DA8F98E4A4FB609A , REFERENCE_DA8F98E4A4FB609A , RUST_63F65003D004FD76 , REFERENCE_63F65003D004FD76 , RUST_854010F25897672D , REFERENCE_854010F25897672D] , } , } ,);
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
