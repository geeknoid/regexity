//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_009";
regexity::regex!(Native0, "Time:\\s+(\\d{4}-\\d{2}-\\d{2}\\S+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Time:\\s+(\\d{4}-\\d{2}-\\d{2}\\S+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "port\\s+(\\d+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "port\\s+(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "swagger:enum\\s+(\\w+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "swagger:enum\\s+(\\w+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "@warp\\s+(\\w+)\\s+(\\d+)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "@warp\\s+(\\w+)\\s+(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Current Speed:\\s+(\\d+)\\s+MHz", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Current Speed:\\s+(\\d+)\\s+MHz", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "ggml_vulkan:\\s+(\\d+)\\s+=.*\\|\\s+uma:\\s+([01])\\s+\\|",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "ggml_vulkan:\\s+(\\d+)\\s+=.*\\|\\s+uma:\\s+([01])\\s+\\|",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "offloaded\\s+(\\d+)/(\\d+)\\s+layers to GPU",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "offloaded\\s+(\\d+)/(\\d+)\\s+layers to GPU",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "/Contents\\s+(\\d+) 0 R", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "/Contents\\s+(\\d+) 0 R", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Device\\s+(\\d+):.*,\\s+(gfx[0-9a-f]+)[\\s:(]",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Device\\s+(\\d+):.*,\\s+(gfx[0-9a-f]+)[\\s:(]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "after\\s+(\\d+)s\\.?", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "after\\s+(\\d+)s\\.?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "TTL=\\d+", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "TTL=\\d+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "/api/v1/clusters/[^/]+", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "/api/v1/clusters/[^/]+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?m)_\\d+", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?m)_\\d+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "/settings/clusters/[^/]+", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "/settings/clusters/[^/]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "/tmp/.+", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "/tmp/.+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "--deployment-token \\S+", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "--deployment-token \\S+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "/api/v1/repocreds/[^/]+", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "/api/v1/repocreds/[^/]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "v\\d+", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "v\\d+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "/api/v1/repositories/[^/]+", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "/api/v1/repositories/[^/]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "--username \\S+", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "--username \\S+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " AUTO_INCREMENT=\\d+", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " AUTO_INCREMENT=\\d+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "--password \\S+", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "--password \\S+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "TCP\\[HOST_FORWARD\\]\\s+\\d+\\s+127\\.0\\.0\\.1\\s+(\\d+)\\s+",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "TCP\\[HOST_FORWARD\\]\\s+\\d+\\s+127\\.0\\.0\\.1\\s+(\\d+)\\s+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\{\\{.+\\s+\\?\\s+'([^']+)'\\s+:\\s+'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\{\\{.+\\s+\\?\\s+'([^']+)'\\s+:\\s+'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "Code:\\s+40(0|3|4)", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "Code:\\s+40(0|3|4)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "sun\\d+i-([a-z0-9]+)", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "sun\\d+i-([a-z0-9]+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "# Source: [^/]+/(.+)", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "# Source: [^/]+/(.+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "git://[^/]+/([^/]+)/", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "git://[^/]+/([^/]+)/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?s)ALTER TABLE dashboard_event_rollup_daily DELETE\\s+WHERE dim_name IN \\((.*?)\\)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?s)ALTER TABLE dashboard_event_rollup_daily DELETE\\s+WHERE dim_name IN \\((.*?)\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "<input[^>]+value=\"([^\"]*)\"[^>]+name=\"",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "<input[^>]+value=\"([^\"]*)\"[^>]+name=\"",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\"@level\":\"\\w+\",", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\"@level\":\"\\w+\",", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?m)-----BEGIN PRIVATE KEY----[\\s\\S]+-----END PRIVATE KEY-----",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?m)-----BEGIN PRIVATE KEY----[\\s\\S]+-----END PRIVATE KEY-----",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16562usize,
        id: "d83e562af54c243b",
        pattern: "Time:\\s+(\\d{4}-\\d{2}-\\d{2}\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L18",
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
        index: 16206usize,
        id: "0fd18d7008e2137c",
        pattern: "port\\s+(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/mysql/db-tools/dbactuator/pkg/components/spiderctl/backend_switch.go#L319",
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
        index: 13786usize,
        id: "cecb8ea30963b769",
        pattern: "swagger:enum\\s+(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/build/openapi3gen/enumscan.go",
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
        index: 16721usize,
        id: "87188cebf087445c",
        pattern: "@warp\\s+(\\w+)\\s+(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Chronicle20/atlas/blob/3b03c29058ff27d59b8a751b0b93dc8228fe196b/services/atlas-messages/atlas.com/messages/command/map/commands_test.go#L37",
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
        index: 4791usize,
        id: "8892b5817eb463b0",
        pattern: "Current Speed:\\s+(\\d+)\\s+MHz",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/lib/numalib/detect_smbios.go",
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
        index: 15668usize,
        id: "92da003fa1668428",
        pattern: "ggml_vulkan:\\s+(\\d+)\\s+=.*\\|\\s+uma:\\s+([01])\\s+\\|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/discover/vulkan.go#L24",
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
        index: 15732usize,
        id: "28f5ddd6d7e2c1a5",
        pattern: "offloaded\\s+(\\d+)/(\\d+)\\s+layers to GPU",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/llm/llama_server.go#L2740",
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
        index: 16076usize,
        id: "550339b825a61978",
        pattern: "/Contents\\s+(\\d+) 0 R",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jclement/treekillbot/blob/6bced3ea5ee0213c06e75cb2c41971738387480e/internal/pdfout/canvas_test.go#L271",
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
        index: 15683usize,
        id: "72948beda0a9b53b",
        pattern: "Device\\s+(\\d+):.*,\\s+(gfx[0-9a-f]+)[\\s:(]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/discover/amd.go#L30",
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
        index: 16098usize,
        id: "6293448dd8c9483f",
        pattern: "after\\s+(\\d+)s\\.?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kittors/CliRelay/blob/1aecb490451db68212aa89cd1070093edd155990/internal/runtime/executor/google_retry_helpers.go#L46",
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
        index: 5187usize,
        id: "08f38f2a8fca8893",
        pattern: "TTL=\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ping/ping_windows.go",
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
        index: 3616usize,
        id: "1853cec42fda3845",
        pattern: "/api/v1/clusters/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 1699usize,
        id: "2667f0f557b610ac",
        pattern: "(?m)_\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/http/request_condition.go",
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
        index: 3651usize,
        id: "26a40c0242214bde",
        pattern: "/settings/clusters/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 3668usize,
        id: "3fc6a622fafc5507",
        pattern: "/tmp/.+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/volume/hostpath/host_path.go",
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
        index: 16416usize,
        id: "50b13b1ab90f2226",
        pattern: "--deployment-token \\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L45",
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
        index: 3617usize,
        id: "955d832d12b302c1",
        pattern: "/api/v1/repocreds/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 16061usize,
        id: "9d2cf5008f34adae",
        pattern: "v\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bayars/goblog/blob/57bb97ef4ee7c9d68025a254bc06393ac1cee8f0/pkg/mod/golang.org/x/tools@v0.17.0/go/packages/packagestest/modules.go#L214",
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
        index: 3618usize,
        id: "a457a6105773da7e",
        pattern: "/api/v1/repositories/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 16417usize,
        id: "c905dcde87887f39",
        pattern: "--username \\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L49",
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
        index: 15765usize,
        id: "caff23ed44d27e42",
        pattern: " AUTO_INCREMENT=\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vitessio/vitess/blob/e5b3f9a6ec1c1c7ea3669cedee0b1b5b0d194a29/go/vt/mysqlctl/schema.go#L51",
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
        index: 16418usize,
        id: "eb6ed0e26a4aa590",
        pattern: "--password \\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L53",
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
        index: 5186usize,
        id: "ce6aadbba670718c",
        pattern: "TCP\\[HOST_FORWARD\\]\\s+\\d+\\s+127\\.0\\.0\\.1\\s+(\\d+)\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/tstest/natlab/vmtest/qemu.go",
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
        index: 8512usize,
        id: "7ede106e01463a7e",
        pattern: "\\{\\{.+\\s+\\?\\s+'([^']+)'\\s+:\\s+'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
        index: 4776usize,
        id: "721fecb02d314f80",
        pattern: "Code:\\s+40(0|3|4)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/structs.go",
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
        index: 16118usize,
        id: "f27ac3fef9c27206",
        pattern: "sun\\d+i-([a-z0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/komari-monitor/komari-agent/blob/8fdab5b336c122de539124166224977dc232b8c9/monitoring/unit/gpu_linux.go#L284",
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
        index: 294usize,
        id: "48c5e9dcaa4f8ce8",
        pattern: "# Source: [^/]+/(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/pkg/cmd/template.go",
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
        index: 16547usize,
        id: "051768154a54a524",
        pattern: "git://[^/]+/([^/]+)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pulumi/pulumi/blob/ec3841d51d5d2dcdd8c94f10e7e02e6469407aca/pkg/cmd/pulumi/packageworkspace/packageworkspace.go#L560",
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
        index: 16615usize,
        id: "587081358bbc48ae",
        pattern: "(?s)ALTER TABLE dashboard_event_rollup_daily DELETE\\s+WHERE dim_name IN \\((.*?)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pug-sh/pug/blob/6968d645272b272a38e8e691d3491f1ee7c536c7/internal/core/insights/rollup_test.go#L765",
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
        index: 16712usize,
        id: "2b543fb8b8893a2e",
        pattern: "<input[^>]+value=\"([^\"]*)\"[^>]+name=\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Kuadrant/mcp-gateway/blob/75fde9b63b3ee24b51caa6147537b73767e80615/tests/e2e/raw_mcp_http.go#L455",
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
        index: 277usize,
        id: "0c7703c0e35b6e1d",
        pattern: "\"@level\":\"\\w+\",",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/agent/syslog.go",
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
        index: 1649usize,
        id: "1362fae352c9defa",
        pattern: "(?m)-----BEGIN PRIVATE KEY----[\\s\\S]+-----END PRIVATE KEY-----",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/forms/apple_client_secret_create.go",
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
    fn setup_rust_d83e562af54c243b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D83E562AF54C243B,
        GROUP_NAME,
        "count_rust_time_s_d_4_d83e562af54c243b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d83e562af54c243b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d83e562af54c243b)]
    fn rust_d83e562af54c243b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d83e562af54c243b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d83e562af54c243b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D83E562AF54C243B,
        GROUP_NAME,
        "count_rust_time_s_d_4_d83e562af54c243b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d83e562af54c243b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d83e562af54c243b)]
    fn reference_d83e562af54c243b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d83e562af54c243b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fd18d7008e2137c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD18D7008E2137C,
        GROUP_NAME,
        "count_rust_port_s_d_0fd18d7008e2137c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd18d7008e2137c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd18d7008e2137c)]
    fn rust_0fd18d7008e2137c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd18d7008e2137c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd18d7008e2137c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD18D7008E2137C,
        GROUP_NAME,
        "count_rust_port_s_d_0fd18d7008e2137c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd18d7008e2137c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd18d7008e2137c)]
    fn reference_0fd18d7008e2137c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd18d7008e2137c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cecb8ea30963b769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CECB8EA30963B769,
        GROUP_NAME,
        "count_rust_swagger_enum_s_w_cecb8ea30963b769"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cecb8ea30963b769)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cecb8ea30963b769)]
    fn rust_cecb8ea30963b769(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cecb8ea30963b769"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cecb8ea30963b769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CECB8EA30963B769,
        GROUP_NAME,
        "count_rust_swagger_enum_s_w_cecb8ea30963b769"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cecb8ea30963b769)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cecb8ea30963b769)]
    fn reference_cecb8ea30963b769(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cecb8ea30963b769"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87188cebf087445c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87188CEBF087445C,
        GROUP_NAME,
        "count_rust_warp_s_w_s_87188cebf087445c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87188cebf087445c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87188cebf087445c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87188cebf087445c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87188cebf087445c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87188cebf087445c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87188cebf087445c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87188cebf087445c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87188cebf087445c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87188cebf087445c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87188cebf087445c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87188cebf087445c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87188cebf087445c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87188cebf087445c)]
    fn rust_87188cebf087445c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87188cebf087445c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87188cebf087445c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87188CEBF087445C,
        GROUP_NAME,
        "count_rust_warp_s_w_s_87188cebf087445c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87188cebf087445c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87188cebf087445c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87188cebf087445c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87188cebf087445c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87188cebf087445c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87188cebf087445c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87188cebf087445c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87188cebf087445c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87188cebf087445c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87188cebf087445c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87188cebf087445c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87188cebf087445c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87188cebf087445c)]
    fn reference_87188cebf087445c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87188cebf087445c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8892b5817eb463b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8892B5817EB463B0,
        GROUP_NAME,
        "count_rust_current_speed_s_d_8892b5817eb463b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8892b5817eb463b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8892b5817eb463b0)]
    fn rust_8892b5817eb463b0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8892b5817eb463b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8892b5817eb463b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8892B5817EB463B0,
        GROUP_NAME,
        "count_rust_current_speed_s_d_8892b5817eb463b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8892b5817eb463b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8892b5817eb463b0)]
    fn reference_8892b5817eb463b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8892b5817eb463b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92da003fa1668428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92DA003FA1668428,
        GROUP_NAME,
        "count_rust_ggml_vulkan_s_d_92da003fa1668428"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92da003fa1668428)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92da003fa1668428)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92da003fa1668428)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92da003fa1668428)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92da003fa1668428)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92da003fa1668428)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92da003fa1668428)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92da003fa1668428)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92da003fa1668428)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92da003fa1668428)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92da003fa1668428)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92da003fa1668428)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92da003fa1668428)]
    fn rust_92da003fa1668428(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92da003fa1668428"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92da003fa1668428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92DA003FA1668428,
        GROUP_NAME,
        "count_rust_ggml_vulkan_s_d_92da003fa1668428"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92da003fa1668428)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92da003fa1668428)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92da003fa1668428)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92da003fa1668428)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92da003fa1668428)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92da003fa1668428)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92da003fa1668428)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92da003fa1668428)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92da003fa1668428)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92da003fa1668428)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92da003fa1668428)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92da003fa1668428)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92da003fa1668428)]
    fn reference_92da003fa1668428(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92da003fa1668428"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28f5ddd6d7e2c1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28F5DDD6D7E2C1A5,
        GROUP_NAME,
        "count_rust_offloaded_s_d_d_28f5ddd6d7e2c1a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28f5ddd6d7e2c1a5)]
    fn rust_28f5ddd6d7e2c1a5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28f5ddd6d7e2c1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f5ddd6d7e2c1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F5DDD6D7E2C1A5,
        GROUP_NAME,
        "count_rust_offloaded_s_d_d_28f5ddd6d7e2c1a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f5ddd6d7e2c1a5)]
    fn reference_28f5ddd6d7e2c1a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f5ddd6d7e2c1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_550339b825a61978(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_550339B825A61978,
        GROUP_NAME,
        "count_rust_contents_s_d_0_550339b825a61978"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_550339b825a61978)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_550339b825a61978)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_550339b825a61978)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_550339b825a61978)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_550339b825a61978)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_550339b825a61978)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_550339b825a61978)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_550339b825a61978)]
    #[bench::space_run(args = (8usize), setup = setup_rust_550339b825a61978)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_550339b825a61978)]
    #[bench::alternating(args = (10usize), setup = setup_rust_550339b825a61978)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_550339b825a61978)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_550339b825a61978)]
    fn rust_550339b825a61978(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_550339b825a61978"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_550339b825a61978(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_550339B825A61978,
        GROUP_NAME,
        "count_rust_contents_s_d_0_550339b825a61978"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_550339b825a61978)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_550339b825a61978)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_550339b825a61978)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_550339b825a61978)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_550339b825a61978)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_550339b825a61978)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_550339b825a61978)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_550339b825a61978)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_550339b825a61978)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_550339b825a61978)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_550339b825a61978)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_550339b825a61978)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_550339b825a61978)]
    fn reference_550339b825a61978(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_550339b825a61978"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72948beda0a9b53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72948BEDA0A9B53B,
        GROUP_NAME,
        "count_rust_device_s_d_s_72948beda0a9b53b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72948beda0a9b53b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72948beda0a9b53b)]
    fn rust_72948beda0a9b53b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72948beda0a9b53b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72948beda0a9b53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72948BEDA0A9B53B,
        GROUP_NAME,
        "count_rust_device_s_d_s_72948beda0a9b53b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72948beda0a9b53b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72948beda0a9b53b)]
    fn reference_72948beda0a9b53b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72948beda0a9b53b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6293448dd8c9483f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6293448DD8C9483F,
        GROUP_NAME,
        "count_rust_after_s_d_s_6293448dd8c9483f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6293448dd8c9483f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6293448dd8c9483f)]
    fn rust_6293448dd8c9483f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6293448dd8c9483f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6293448dd8c9483f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6293448DD8C9483F,
        GROUP_NAME,
        "count_rust_after_s_d_s_6293448dd8c9483f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6293448dd8c9483f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6293448dd8c9483f)]
    fn reference_6293448dd8c9483f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6293448dd8c9483f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08f38f2a8fca8893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08F38F2A8FCA8893, GROUP_NAME, "count_rust_ttl_d_08f38f2a8fca8893")]
    #[bench::empty(args = (0usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08f38f2a8fca8893)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08f38f2a8fca8893)]
    fn rust_08f38f2a8fca8893(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08f38f2a8fca8893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08f38f2a8fca8893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08F38F2A8FCA8893,
        GROUP_NAME,
        "count_rust_ttl_d_08f38f2a8fca8893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08f38f2a8fca8893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08f38f2a8fca8893)]
    fn reference_08f38f2a8fca8893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08f38f2a8fca8893"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1853cec42fda3845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1853CEC42FDA3845,
        GROUP_NAME,
        "count_rust_api_v1_clusters_1853cec42fda3845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1853cec42fda3845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1853cec42fda3845)]
    fn rust_1853cec42fda3845(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1853cec42fda3845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1853cec42fda3845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1853CEC42FDA3845,
        GROUP_NAME,
        "count_rust_api_v1_clusters_1853cec42fda3845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1853cec42fda3845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1853cec42fda3845)]
    fn reference_1853cec42fda3845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1853cec42fda3845"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2667f0f557b610ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2667F0F557B610AC, GROUP_NAME, "count_rust_m_d_2667f0f557b610ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2667f0f557b610ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2667f0f557b610ac)]
    fn rust_2667f0f557b610ac(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2667f0f557b610ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2667f0f557b610ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2667F0F557B610AC,
        GROUP_NAME,
        "count_rust_m_d_2667f0f557b610ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2667f0f557b610ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2667f0f557b610ac)]
    fn reference_2667f0f557b610ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2667f0f557b610ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26a40c0242214bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26A40C0242214BDE,
        GROUP_NAME,
        "count_rust_settings_clusters_26a40c0242214bde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26a40c0242214bde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26a40c0242214bde)]
    fn rust_26a40c0242214bde(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26a40c0242214bde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26a40c0242214bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26A40C0242214BDE,
        GROUP_NAME,
        "count_rust_settings_clusters_26a40c0242214bde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26a40c0242214bde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26a40c0242214bde)]
    fn reference_26a40c0242214bde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26a40c0242214bde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fc6a622fafc5507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FC6A622FAFC5507, GROUP_NAME, "count_rust_tmp_3fc6a622fafc5507")]
    #[bench::empty(args = (0usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fc6a622fafc5507)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fc6a622fafc5507)]
    fn rust_3fc6a622fafc5507(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fc6a622fafc5507"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc6a622fafc5507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC6A622FAFC5507,
        GROUP_NAME,
        "count_rust_tmp_3fc6a622fafc5507"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc6a622fafc5507)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc6a622fafc5507)]
    fn reference_3fc6a622fafc5507(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc6a622fafc5507"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50b13b1ab90f2226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50B13B1AB90F2226,
        GROUP_NAME,
        "count_rust_deployment_token_s_50b13b1ab90f2226"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50b13b1ab90f2226)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50b13b1ab90f2226)]
    fn rust_50b13b1ab90f2226(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50b13b1ab90f2226"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50b13b1ab90f2226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50B13B1AB90F2226,
        GROUP_NAME,
        "count_rust_deployment_token_s_50b13b1ab90f2226"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50b13b1ab90f2226)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50b13b1ab90f2226)]
    fn reference_50b13b1ab90f2226(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50b13b1ab90f2226"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_955d832d12b302c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_955D832D12B302C1,
        GROUP_NAME,
        "count_rust_api_v1_repocreds_955d832d12b302c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_955d832d12b302c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_955d832d12b302c1)]
    fn rust_955d832d12b302c1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_955d832d12b302c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_955d832d12b302c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_955D832D12B302C1,
        GROUP_NAME,
        "count_rust_api_v1_repocreds_955d832d12b302c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_955d832d12b302c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_955d832d12b302c1)]
    fn reference_955d832d12b302c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_955d832d12b302c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d2cf5008f34adae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D2CF5008F34ADAE, GROUP_NAME, "count_rust_v_d_9d2cf5008f34adae")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2cf5008f34adae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2cf5008f34adae)]
    fn rust_9d2cf5008f34adae(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2cf5008f34adae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2cf5008f34adae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2CF5008F34ADAE,
        GROUP_NAME,
        "count_rust_v_d_9d2cf5008f34adae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2cf5008f34adae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2cf5008f34adae)]
    fn reference_9d2cf5008f34adae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2cf5008f34adae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a457a6105773da7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A457A6105773DA7E,
        GROUP_NAME,
        "count_rust_api_v1_repositories_a457a6105773da7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a457a6105773da7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a457a6105773da7e)]
    fn rust_a457a6105773da7e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a457a6105773da7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a457a6105773da7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A457A6105773DA7E,
        GROUP_NAME,
        "count_rust_api_v1_repositories_a457a6105773da7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a457a6105773da7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a457a6105773da7e)]
    fn reference_a457a6105773da7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a457a6105773da7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c905dcde87887f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C905DCDE87887F39,
        GROUP_NAME,
        "count_rust_username_s_c905dcde87887f39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c905dcde87887f39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c905dcde87887f39)]
    fn rust_c905dcde87887f39(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c905dcde87887f39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c905dcde87887f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C905DCDE87887F39,
        GROUP_NAME,
        "count_rust_username_s_c905dcde87887f39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c905dcde87887f39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c905dcde87887f39)]
    fn reference_c905dcde87887f39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c905dcde87887f39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caff23ed44d27e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAFF23ED44D27E42,
        GROUP_NAME,
        "count_rust_auto_increment_d_caff23ed44d27e42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caff23ed44d27e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caff23ed44d27e42)]
    fn rust_caff23ed44d27e42(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caff23ed44d27e42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caff23ed44d27e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAFF23ED44D27E42,
        GROUP_NAME,
        "count_rust_auto_increment_d_caff23ed44d27e42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caff23ed44d27e42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caff23ed44d27e42)]
    fn reference_caff23ed44d27e42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caff23ed44d27e42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb6ed0e26a4aa590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB6ED0E26A4AA590,
        GROUP_NAME,
        "count_rust_password_s_eb6ed0e26a4aa590"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb6ed0e26a4aa590)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb6ed0e26a4aa590)]
    fn rust_eb6ed0e26a4aa590(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb6ed0e26a4aa590"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb6ed0e26a4aa590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB6ED0E26A4AA590,
        GROUP_NAME,
        "count_rust_password_s_eb6ed0e26a4aa590"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb6ed0e26a4aa590)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb6ed0e26a4aa590)]
    fn reference_eb6ed0e26a4aa590(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb6ed0e26a4aa590"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce6aadbba670718c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE6AADBBA670718C,
        GROUP_NAME,
        "count_rust_tcp_host_forward_s_ce6aadbba670718c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce6aadbba670718c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce6aadbba670718c)]
    fn rust_ce6aadbba670718c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce6aadbba670718c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce6aadbba670718c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE6AADBBA670718C,
        GROUP_NAME,
        "count_rust_tcp_host_forward_s_ce6aadbba670718c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce6aadbba670718c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce6aadbba670718c)]
    fn reference_ce6aadbba670718c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce6aadbba670718c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ede106e01463a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EDE106E01463A7E,
        GROUP_NAME,
        "count_rust_s_s_s_s_7ede106e01463a7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ede106e01463a7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ede106e01463a7e)]
    fn rust_7ede106e01463a7e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ede106e01463a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ede106e01463a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EDE106E01463A7E,
        GROUP_NAME,
        "count_rust_s_s_s_s_7ede106e01463a7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ede106e01463a7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ede106e01463a7e)]
    fn reference_7ede106e01463a7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ede106e01463a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_721fecb02d314f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_721FECB02D314F80,
        GROUP_NAME,
        "count_rust_code_s_40_0_721fecb02d314f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_721fecb02d314f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_721fecb02d314f80)]
    fn rust_721fecb02d314f80(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_721fecb02d314f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_721fecb02d314f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_721FECB02D314F80,
        GROUP_NAME,
        "count_rust_code_s_40_0_721fecb02d314f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_721fecb02d314f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_721fecb02d314f80)]
    fn reference_721fecb02d314f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_721fecb02d314f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f27ac3fef9c27206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F27AC3FEF9C27206,
        GROUP_NAME,
        "count_rust_sun_d_i_a_f27ac3fef9c27206"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f27ac3fef9c27206)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f27ac3fef9c27206)]
    fn rust_f27ac3fef9c27206(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f27ac3fef9c27206"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f27ac3fef9c27206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F27AC3FEF9C27206,
        GROUP_NAME,
        "count_rust_sun_d_i_a_f27ac3fef9c27206"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f27ac3fef9c27206)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f27ac3fef9c27206)]
    fn reference_f27ac3fef9c27206(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f27ac3fef9c27206"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48c5e9dcaa4f8ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48C5E9DCAA4F8CE8,
        GROUP_NAME,
        "count_rust_source_48c5e9dcaa4f8ce8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48c5e9dcaa4f8ce8)]
    fn rust_48c5e9dcaa4f8ce8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48c5e9dcaa4f8ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48c5e9dcaa4f8ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48C5E9DCAA4F8CE8,
        GROUP_NAME,
        "count_rust_source_48c5e9dcaa4f8ce8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48c5e9dcaa4f8ce8)]
    fn reference_48c5e9dcaa4f8ce8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48c5e9dcaa4f8ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_051768154a54a524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_051768154A54A524, GROUP_NAME, "count_rust_git_051768154a54a524")]
    #[bench::empty(args = (0usize), setup = setup_rust_051768154a54a524)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_051768154a54a524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_051768154a54a524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_051768154a54a524)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_051768154a54a524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_051768154a54a524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_051768154a54a524)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_051768154a54a524)]
    #[bench::space_run(args = (8usize), setup = setup_rust_051768154a54a524)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_051768154a54a524)]
    #[bench::alternating(args = (10usize), setup = setup_rust_051768154a54a524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_051768154a54a524)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_051768154a54a524)]
    fn rust_051768154a54a524(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_051768154a54a524"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_051768154a54a524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_051768154A54A524,
        GROUP_NAME,
        "count_rust_git_051768154a54a524"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_051768154a54a524)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_051768154a54a524)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_051768154a54a524)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_051768154a54a524)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_051768154a54a524)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_051768154a54a524)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_051768154a54a524)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_051768154a54a524)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_051768154a54a524)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_051768154a54a524)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_051768154a54a524)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_051768154a54a524)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_051768154a54a524)]
    fn reference_051768154a54a524(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_051768154a54a524"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_587081358bbc48ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_587081358BBC48AE,
        GROUP_NAME,
        "count_rust_s_alter_table_dashboard_587081358bbc48ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_587081358bbc48ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_587081358bbc48ae)]
    fn rust_587081358bbc48ae(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_587081358bbc48ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_587081358bbc48ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_587081358BBC48AE,
        GROUP_NAME,
        "count_rust_s_alter_table_dashboard_587081358bbc48ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_587081358bbc48ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_587081358bbc48ae)]
    fn reference_587081358bbc48ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_587081358bbc48ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b543fb8b8893a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B543FB8B8893A2E,
        GROUP_NAME,
        "count_rust_input_value_name_2b543fb8b8893a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b543fb8b8893a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b543fb8b8893a2e)]
    fn rust_2b543fb8b8893a2e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b543fb8b8893a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b543fb8b8893a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B543FB8B8893A2E,
        GROUP_NAME,
        "count_rust_input_value_name_2b543fb8b8893a2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b543fb8b8893a2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b543fb8b8893a2e)]
    fn reference_2b543fb8b8893a2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b543fb8b8893a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c7703c0e35b6e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C7703C0E35B6E1D,
        GROUP_NAME,
        "count_rust_level_w_0c7703c0e35b6e1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c7703c0e35b6e1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c7703c0e35b6e1d)]
    fn rust_0c7703c0e35b6e1d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c7703c0e35b6e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c7703c0e35b6e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C7703C0E35B6E1D,
        GROUP_NAME,
        "count_rust_level_w_0c7703c0e35b6e1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c7703c0e35b6e1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c7703c0e35b6e1d)]
    fn reference_0c7703c0e35b6e1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c7703c0e35b6e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1362fae352c9defa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1362FAE352C9DEFA,
        GROUP_NAME,
        "count_rust_m_begin_private_key_1362fae352c9defa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1362fae352c9defa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1362fae352c9defa)]
    fn rust_1362fae352c9defa(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1362fae352c9defa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1362fae352c9defa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1362FAE352C9DEFA,
        GROUP_NAME,
        "count_rust_m_begin_private_key_1362fae352c9defa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1362fae352c9defa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1362fae352c9defa)]
    fn reference_1362fae352c9defa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1362fae352c9defa"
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
                criterion::BenchmarkId::new(RUST_D83E562AF54C243B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d83e562af54c243b(regime);
                    bencher.iter(|| rust_d83e562af54c243b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D83E562AF54C243B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d83e562af54c243b(regime);
                    bencher.iter(|| reference_d83e562af54c243b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FD18D7008E2137C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd18d7008e2137c(regime);
                    bencher.iter(|| rust_0fd18d7008e2137c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD18D7008E2137C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd18d7008e2137c(regime);
                    bencher.iter(|| reference_0fd18d7008e2137c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CECB8EA30963B769.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cecb8ea30963b769(regime);
                    bencher.iter(|| rust_cecb8ea30963b769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CECB8EA30963B769.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cecb8ea30963b769(regime);
                    bencher.iter(|| reference_cecb8ea30963b769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87188CEBF087445C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87188cebf087445c(regime);
                    bencher.iter(|| rust_87188cebf087445c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87188CEBF087445C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87188cebf087445c(regime);
                    bencher.iter(|| reference_87188cebf087445c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8892B5817EB463B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8892b5817eb463b0(regime);
                    bencher.iter(|| rust_8892b5817eb463b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8892B5817EB463B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8892b5817eb463b0(regime);
                    bencher.iter(|| reference_8892b5817eb463b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92DA003FA1668428.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92da003fa1668428(regime);
                    bencher.iter(|| rust_92da003fa1668428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92DA003FA1668428.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92da003fa1668428(regime);
                    bencher.iter(|| reference_92da003fa1668428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28F5DDD6D7E2C1A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28f5ddd6d7e2c1a5(regime);
                    bencher.iter(|| rust_28f5ddd6d7e2c1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F5DDD6D7E2C1A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f5ddd6d7e2c1a5(regime);
                    bencher.iter(|| reference_28f5ddd6d7e2c1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_550339B825A61978.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_550339b825a61978(regime);
                    bencher.iter(|| rust_550339b825a61978(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_550339B825A61978.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_550339b825a61978(regime);
                    bencher.iter(|| reference_550339b825a61978(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72948BEDA0A9B53B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72948beda0a9b53b(regime);
                    bencher.iter(|| rust_72948beda0a9b53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72948BEDA0A9B53B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72948beda0a9b53b(regime);
                    bencher.iter(|| reference_72948beda0a9b53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6293448DD8C9483F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6293448dd8c9483f(regime);
                    bencher.iter(|| rust_6293448dd8c9483f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6293448DD8C9483F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6293448dd8c9483f(regime);
                    bencher.iter(|| reference_6293448dd8c9483f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08F38F2A8FCA8893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08f38f2a8fca8893(regime);
                    bencher.iter(|| rust_08f38f2a8fca8893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08F38F2A8FCA8893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08f38f2a8fca8893(regime);
                    bencher.iter(|| reference_08f38f2a8fca8893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1853CEC42FDA3845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1853cec42fda3845(regime);
                    bencher.iter(|| rust_1853cec42fda3845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1853CEC42FDA3845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1853cec42fda3845(regime);
                    bencher.iter(|| reference_1853cec42fda3845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2667F0F557B610AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2667f0f557b610ac(regime);
                    bencher.iter(|| rust_2667f0f557b610ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2667F0F557B610AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2667f0f557b610ac(regime);
                    bencher.iter(|| reference_2667f0f557b610ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26A40C0242214BDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26a40c0242214bde(regime);
                    bencher.iter(|| rust_26a40c0242214bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26A40C0242214BDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26a40c0242214bde(regime);
                    bencher.iter(|| reference_26a40c0242214bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FC6A622FAFC5507.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fc6a622fafc5507(regime);
                    bencher.iter(|| rust_3fc6a622fafc5507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC6A622FAFC5507.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc6a622fafc5507(regime);
                    bencher.iter(|| reference_3fc6a622fafc5507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50B13B1AB90F2226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50b13b1ab90f2226(regime);
                    bencher.iter(|| rust_50b13b1ab90f2226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50B13B1AB90F2226.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50b13b1ab90f2226(regime);
                    bencher.iter(|| reference_50b13b1ab90f2226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_955D832D12B302C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_955d832d12b302c1(regime);
                    bencher.iter(|| rust_955d832d12b302c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_955D832D12B302C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_955d832d12b302c1(regime);
                    bencher.iter(|| reference_955d832d12b302c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D2CF5008F34ADAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2cf5008f34adae(regime);
                    bencher.iter(|| rust_9d2cf5008f34adae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2CF5008F34ADAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2cf5008f34adae(regime);
                    bencher.iter(|| reference_9d2cf5008f34adae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A457A6105773DA7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a457a6105773da7e(regime);
                    bencher.iter(|| rust_a457a6105773da7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A457A6105773DA7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a457a6105773da7e(regime);
                    bencher.iter(|| reference_a457a6105773da7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C905DCDE87887F39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c905dcde87887f39(regime);
                    bencher.iter(|| rust_c905dcde87887f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C905DCDE87887F39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c905dcde87887f39(regime);
                    bencher.iter(|| reference_c905dcde87887f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAFF23ED44D27E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caff23ed44d27e42(regime);
                    bencher.iter(|| rust_caff23ed44d27e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAFF23ED44D27E42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caff23ed44d27e42(regime);
                    bencher.iter(|| reference_caff23ed44d27e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB6ED0E26A4AA590.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb6ed0e26a4aa590(regime);
                    bencher.iter(|| rust_eb6ed0e26a4aa590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB6ED0E26A4AA590.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb6ed0e26a4aa590(regime);
                    bencher.iter(|| reference_eb6ed0e26a4aa590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE6AADBBA670718C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce6aadbba670718c(regime);
                    bencher.iter(|| rust_ce6aadbba670718c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE6AADBBA670718C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce6aadbba670718c(regime);
                    bencher.iter(|| reference_ce6aadbba670718c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EDE106E01463A7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ede106e01463a7e(regime);
                    bencher.iter(|| rust_7ede106e01463a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EDE106E01463A7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ede106e01463a7e(regime);
                    bencher.iter(|| reference_7ede106e01463a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_721FECB02D314F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_721fecb02d314f80(regime);
                    bencher.iter(|| rust_721fecb02d314f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_721FECB02D314F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_721fecb02d314f80(regime);
                    bencher.iter(|| reference_721fecb02d314f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F27AC3FEF9C27206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f27ac3fef9c27206(regime);
                    bencher.iter(|| rust_f27ac3fef9c27206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F27AC3FEF9C27206.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f27ac3fef9c27206(regime);
                    bencher.iter(|| reference_f27ac3fef9c27206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48C5E9DCAA4F8CE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48c5e9dcaa4f8ce8(regime);
                    bencher.iter(|| rust_48c5e9dcaa4f8ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48C5E9DCAA4F8CE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48c5e9dcaa4f8ce8(regime);
                    bencher.iter(|| reference_48c5e9dcaa4f8ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_051768154A54A524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_051768154a54a524(regime);
                    bencher.iter(|| rust_051768154a54a524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_051768154A54A524.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_051768154a54a524(regime);
                    bencher.iter(|| reference_051768154a54a524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_587081358BBC48AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_587081358bbc48ae(regime);
                    bencher.iter(|| rust_587081358bbc48ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_587081358BBC48AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_587081358bbc48ae(regime);
                    bencher.iter(|| reference_587081358bbc48ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B543FB8B8893A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b543fb8b8893a2e(regime);
                    bencher.iter(|| rust_2b543fb8b8893a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B543FB8B8893A2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b543fb8b8893a2e(regime);
                    bencher.iter(|| reference_2b543fb8b8893a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C7703C0E35B6E1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c7703c0e35b6e1d(regime);
                    bencher.iter(|| rust_0c7703c0e35b6e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C7703C0E35B6E1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c7703c0e35b6e1d(regime);
                    bencher.iter(|| reference_0c7703c0e35b6e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1362FAE352C9DEFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1362fae352c9defa(regime);
                    bencher.iter(|| rust_1362fae352c9defa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1362FAE352C9DEFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1362fae352c9defa(regime);
                    bencher.iter(|| reference_1362fae352c9defa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D83E562AF54C243B , REFERENCE_D83E562AF54C243B , RUST_0FD18D7008E2137C , REFERENCE_0FD18D7008E2137C , RUST_CECB8EA30963B769 , REFERENCE_CECB8EA30963B769 , RUST_87188CEBF087445C , REFERENCE_87188CEBF087445C , RUST_8892B5817EB463B0 , REFERENCE_8892B5817EB463B0 , RUST_92DA003FA1668428 , REFERENCE_92DA003FA1668428 , RUST_28F5DDD6D7E2C1A5 , REFERENCE_28F5DDD6D7E2C1A5 , RUST_550339B825A61978 , REFERENCE_550339B825A61978 , RUST_72948BEDA0A9B53B , REFERENCE_72948BEDA0A9B53B , RUST_6293448DD8C9483F , REFERENCE_6293448DD8C9483F , RUST_08F38F2A8FCA8893 , REFERENCE_08F38F2A8FCA8893 , RUST_1853CEC42FDA3845 , REFERENCE_1853CEC42FDA3845 , RUST_2667F0F557B610AC , REFERENCE_2667F0F557B610AC , RUST_26A40C0242214BDE , REFERENCE_26A40C0242214BDE , RUST_3FC6A622FAFC5507 , REFERENCE_3FC6A622FAFC5507 , RUST_50B13B1AB90F2226 , REFERENCE_50B13B1AB90F2226 , RUST_955D832D12B302C1 , REFERENCE_955D832D12B302C1 , RUST_9D2CF5008F34ADAE , REFERENCE_9D2CF5008F34ADAE , RUST_A457A6105773DA7E , REFERENCE_A457A6105773DA7E , RUST_C905DCDE87887F39 , REFERENCE_C905DCDE87887F39 , RUST_CAFF23ED44D27E42 , REFERENCE_CAFF23ED44D27E42 , RUST_EB6ED0E26A4AA590 , REFERENCE_EB6ED0E26A4AA590 , RUST_CE6AADBBA670718C , REFERENCE_CE6AADBBA670718C , RUST_7EDE106E01463A7E , REFERENCE_7EDE106E01463A7E , RUST_721FECB02D314F80 , REFERENCE_721FECB02D314F80 , RUST_F27AC3FEF9C27206 , REFERENCE_F27AC3FEF9C27206 , RUST_48C5E9DCAA4F8CE8 , REFERENCE_48C5E9DCAA4F8CE8 , RUST_051768154A54A524 , REFERENCE_051768154A54A524 , RUST_587081358BBC48AE , REFERENCE_587081358BBC48AE , RUST_2B543FB8B8893A2E , REFERENCE_2B543FB8B8893A2E , RUST_0C7703C0E35B6E1D , REFERENCE_0C7703C0E35B6E1D , RUST_1362FAE352C9DEFA , REFERENCE_1362FAE352C9DEFA] , } , } ,);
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
