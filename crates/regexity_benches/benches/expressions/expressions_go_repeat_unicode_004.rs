//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_004";
regexity::regex!(
    Native0,
    "OpenDSObject\\(\\\"(?i)(ldaps?://[\\S]+)\\\", ?\\\"([\\S]+)\\\", ?\\\"([\\S]+)\\\",[ \\d]+\\)",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "OpenDSObject\\(\\\"(?i)(ldaps?://[\\S]+)\\\", ?\\\"([\\S]+)\\\", ?\\\"([\\S]+)\\\",[ \\d]+\\)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.(\\d+[BHSD])", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.(\\d+[BHSD])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Time: (\\S+\\s{1,2}\\S+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Time: (\\S+\\s{1,2}\\S+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?m)# !include:(.+.yaml)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?m)# !include:(.+.yaml)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "version=(\\d+\\.\\d+)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "version=(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "https://github\\.com/([^/]+/[^/]+)/", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "https://github\\.com/([^/]+/[^/]+)/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "@\\{(\\w+:\\w+)\\}", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "@\\{(\\w+:\\w+)\\}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "go(\\d+\\.\\d+\\.\\d+).*", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "go(\\d+\\.\\d+\\.\\d+).*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "<FILE Name=\"/boot/config/plugins/tailscale/tailscale_(\\d+\\.\\d+\\.\\d+)_[a-z0-9]+.tgz\">",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "<FILE Name=\"/boot/config/plugins/tailscale/tailscale_(\\d+\\.\\d+\\.\\d+)_[a-z0-9]+.tgz\">",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "Process exited with code (-?\\d+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "Process exited with code (-?\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "version (\\d[\\.\\d+]+)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "version (\\d[\\.\\d+]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\\"(enable\\w+)\\\":null", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\\"(enable\\w+)\\\":null", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "<node name=\"(Script\\d+)\"", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "<node name=\"(Script\\d+)\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\((Enforcing job modify index.*)\\)",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\((Enforcing job modify index.*)\\)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "listening on (https?://[^\\s]+)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "listening on (https?://[^\\s]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?s)id=\"copyright-notices\">(.+?)</ul>",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?s)id=\"copyright-notices\">(.+?)</ul>",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "one of the following scopes: \\[(.+?)]",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "one of the following scopes: \\[(.+?)]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "``([^\n]+?)``", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "``([^\n]+?)``", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "Killed process ([0-9]+) \\((.+)\\)", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Killed process ([0-9]+) \\((.+)\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "s\\.router\\.Handle\\(\"([A-Z]+)\",\\s*\"([^\"]+)\"",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "s\\.router\\.Handle\\(\"([A-Z]+)\",\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "args\\.(.+)", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "args\\.(.+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Process running with session ID (\\d+)",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Process running with session ID (\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "__meta_kubernetes_ingress_label_(.+)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "__meta_kubernetes_ingress_label_(.+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "algorithm=(\\w+)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "algorithm=(\\w+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "__meta_kubernetes_node_label_(.+)", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "__meta_kubernetes_node_label_(.+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "pid=(\\d+)", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "pid=(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "__meta_kubernetes_service_label_(.+)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "__meta_kubernetes_service_label_(.+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ":(\\w+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ":(\\w+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "zenodo[.](.+)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "zenodo[.](.+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Logs are available at ([^\\r\\n]+)", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Logs are available at ([^\\r\\n]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "id=([^:]+)", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "id=([^:]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "/releases/tag/([^/?#\"]+)", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "/releases/tag/([^/?#\"]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16635usize,
        id: "80e89c7ec3d970ea",
        pattern: "OpenDSObject\\(\\\"(?i)(ldaps?://[\\S]+)\\\", ?\\\"([\\S]+)\\\", ?\\\"([\\S]+)\\\",[ \\d]+\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/ldap/ldap.go#L45",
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
        index: 15738usize,
        id: "3557262b7246ad80",
        pattern: "\\.(\\d+[BHSD])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/arm64/instruction.go#L21",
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
        index: 16561usize,
        id: "9699b4936412de97",
        pattern: "Time: (\\S+\\s{1,2}\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L15",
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
        index: 1641usize,
        id: "b850014d7c522c6d",
        pattern: "(?m)# !include:(.+.yaml)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/utils/yaml/preprocess.go",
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
        index: 13888usize,
        id: "be0c54c65c5ae0d5",
        pattern: "version=(\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/chef/auth.go",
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
        index: 13394usize,
        id: "3ea3ca59627c6e3e",
        pattern: "https://github\\.com/([^/]+/[^/]+)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/attestation/verify/verify.go",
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
        index: 4559usize,
        id: "6e7fee316a0bdf74",
        pattern: "@\\{(\\w+:\\w+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/secret.go",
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
        index: 13338usize,
        id: "27aab5e290e7101f",
        pattern: "go(\\d+\\.\\d+\\.\\d+).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/internal/internal.go",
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
        index: 4294usize,
        id: "905b6d3291fbffba",
        pattern: "<FILE Name=\"/boot/config/plugins/tailscale/tailscale_(\\d+\\.\\d+\\.\\d+)_[a-z0-9]+.tgz\">",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/clientupdate/clientupdate.go",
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
        index: 16350usize,
        id: "a0de67c39480b02a",
        pattern: "Process exited with code (-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AwaisCh360/Office-Test/blob/6b666cc5c0e7c8f8bf0c67955bb3a7de3d46e0bb/strix/strix/interface/tui/internal/render/terminal.go#L21",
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
        index: 13886usize,
        id: "f476746bcb0afaa6",
        pattern: "version (\\d[\\.\\d+]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/drivers/qemu/driver.go",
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
        index: 6231usize,
        id: "3410a7c57d50fb48",
        pattern: "\\\"(enable\\w+)\\\":null",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/lowercase_camel_json.go",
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
        index: 16666usize,
        id: "e551efe3293da74e",
        pattern: "<node name=\"(Script\\d+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zigai/kwinl/blob/2020d34dd7acd9443539d9a070613419b2af9d39/main.go#L3544",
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
        index: 6386usize,
        id: "dfcb0abdbad563b9",
        pattern: "\\((Enforcing job modify index.*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/job_run.go",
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
        index: 16348usize,
        id: "75672c6df477147a",
        pattern: "listening on (https?://[^\\s]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ricrsantos/ai_workflow_hero/blob/62d379e62c370bf607390244d0a350183fddb6b5/internal/adapters/opencode/adapter.go#L63",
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
        index: 1743usize,
        id: "b6cc8b62a6ddaa50",
        pattern: "(?s)id=\"copyright-notices\">(.+?)</ul>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/copyrights.go",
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
        index: 13599usize,
        id: "d1f48dd57cb48554",
        pattern: "one of the following scopes: \\[(.+?)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/project/shared/queries/queries.go",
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
        index: 16235usize,
        id: "d219b88ae072b8cc",
        pattern: "``([^\n]+?)``",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prismatic-koi/nixos-config/blob/e9394d5eda481cf96e90b620e7b30b0dfdf4b4a5/modules/programs/prism/prism/internal/doclint/tokens.go#L59",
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
        index: 4922usize,
        id: "4930e0bbe5fb3af0",
        pattern: "Killed process ([0-9]+) \\((.+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/third_party/forked/cadvisor/oomparser/oomparser_linux.go",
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
        index: 16163usize,
        id: "b00561f0577675de",
        pattern: "s\\.router\\.Handle\\(\"([A-Z]+)\",\\s*\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AnubisWatch/AnubisWatch/blob/151213c000c3e2d4e3f7fb38e65ffd488ddd44be/internal/api/openapi_test.go#L29",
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
        index: 13078usize,
        id: "0795ca0a507f13a0",
        pattern: "args\\.(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/caddyfile/importargs.go",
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
        index: 16351usize,
        id: "2e678f450f899ef8",
        pattern: "Process running with session ID (\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AwaisCh360/Office-Test/blob/6b666cc5c0e7c8f8bf0c67955bb3a7de3d46e0bb/strix/strix/interface/tui/internal/render/terminal.go#L22",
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
        index: 13017usize,
        id: "3f958e113c60a4a9",
        pattern: "__meta_kubernetes_ingress_label_(.+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/clemenko/prometheus/blob/5fe03387bd3e9e2d39fcfa5afe49c126e28d3f98/k8s/prometheus.yml",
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
        index: 13055usize,
        id: "40e9006d47186546",
        pattern: "algorithm=(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/chef/auth.go",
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
        index: 13018usize,
        id: "6808129c85171da8",
        pattern: "__meta_kubernetes_node_label_(.+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/clemenko/prometheus/blob/5fe03387bd3e9e2d39fcfa5afe49c126e28d3f98/k8s/prometheus.yml",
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
        index: 16449usize,
        id: "691b7546eac06b77",
        pattern: "pid=(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dododook/FlowZ/blob/e0902e8c9aa8a0baa60ae840d5582edd49781b01/helper-linux/helper.go#L287",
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
        index: 13019usize,
        id: "802808d56b4405d5",
        pattern: "__meta_kubernetes_service_label_(.+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/clemenko/prometheus/blob/5fe03387bd3e9e2d39fcfa5afe49c126e28d3f98/k8s/prometheus.yml",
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
        index: 16164usize,
        id: "946d3a23f985a1ce",
        pattern: ":(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AnubisWatch/AnubisWatch/blob/151213c000c3e2d4e3f7fb38e65ffd488ddd44be/internal/api/openapi_test.go#L30",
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
        index: 13934usize,
        id: "a7569aec8a96e964",
        pattern: "zenodo[.](.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/doi/zenodo.go",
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
        index: 16191usize,
        id: "be70832c988175b4",
        pattern: "Logs are available at ([^\\r\\n]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/retina/blob/9ed63b100d6a25ae84c4122c7e6f57f56652cdf4/pkg/capture/provider/network_capture_win.go#L312",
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
        index: 13453usize,
        id: "cf5bf21a02451819",
        pattern: "id=([^:]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/tui/tcell.go",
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
        index: 16337usize,
        id: "d349dfdc10d2c1e5",
        pattern: "/releases/tag/([^/?#\"]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/intentdriven/abcd/blob/e6efe28f475fa8f78c651bb9f3166fd4e2f8cd22/internal/core/update/update.go#L424",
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
    fn setup_rust_80e89c7ec3d970ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80E89C7EC3D970EA,
        GROUP_NAME,
        "count_rust_opendsobject_i_ldaps_s_80e89c7ec3d970ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80e89c7ec3d970ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80e89c7ec3d970ea)]
    fn rust_80e89c7ec3d970ea(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80e89c7ec3d970ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80e89c7ec3d970ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80E89C7EC3D970EA,
        GROUP_NAME,
        "count_rust_opendsobject_i_ldaps_s_80e89c7ec3d970ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80e89c7ec3d970ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80e89c7ec3d970ea)]
    fn reference_80e89c7ec3d970ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80e89c7ec3d970ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3557262b7246ad80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3557262B7246AD80,
        GROUP_NAME,
        "count_rust_d_bhsd_3557262b7246ad80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3557262b7246ad80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3557262b7246ad80)]
    fn rust_3557262b7246ad80(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3557262b7246ad80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3557262b7246ad80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3557262B7246AD80,
        GROUP_NAME,
        "count_rust_d_bhsd_3557262b7246ad80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3557262b7246ad80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3557262b7246ad80)]
    fn reference_3557262b7246ad80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3557262b7246ad80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9699b4936412de97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9699B4936412DE97,
        GROUP_NAME,
        "count_rust_time_s_s_1_9699b4936412de97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9699b4936412de97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9699b4936412de97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9699b4936412de97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9699b4936412de97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9699b4936412de97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9699b4936412de97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9699b4936412de97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9699b4936412de97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9699b4936412de97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9699b4936412de97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9699b4936412de97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9699b4936412de97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9699b4936412de97)]
    fn rust_9699b4936412de97(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9699b4936412de97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9699b4936412de97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9699B4936412DE97,
        GROUP_NAME,
        "count_rust_time_s_s_1_9699b4936412de97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9699b4936412de97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9699b4936412de97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9699b4936412de97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9699b4936412de97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9699b4936412de97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9699b4936412de97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9699b4936412de97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9699b4936412de97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9699b4936412de97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9699b4936412de97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9699b4936412de97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9699b4936412de97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9699b4936412de97)]
    fn reference_9699b4936412de97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9699b4936412de97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b850014d7c522c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B850014D7C522C6D,
        GROUP_NAME,
        "count_rust_m_include_yaml_b850014d7c522c6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b850014d7c522c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b850014d7c522c6d)]
    fn rust_b850014d7c522c6d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b850014d7c522c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b850014d7c522c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B850014D7C522C6D,
        GROUP_NAME,
        "count_rust_m_include_yaml_b850014d7c522c6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b850014d7c522c6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b850014d7c522c6d)]
    fn reference_b850014d7c522c6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b850014d7c522c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be0c54c65c5ae0d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE0C54C65C5AE0D5,
        GROUP_NAME,
        "count_rust_version_d_d_be0c54c65c5ae0d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be0c54c65c5ae0d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be0c54c65c5ae0d5)]
    fn rust_be0c54c65c5ae0d5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be0c54c65c5ae0d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be0c54c65c5ae0d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE0C54C65C5AE0D5,
        GROUP_NAME,
        "count_rust_version_d_d_be0c54c65c5ae0d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be0c54c65c5ae0d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be0c54c65c5ae0d5)]
    fn reference_be0c54c65c5ae0d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be0c54c65c5ae0d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ea3ca59627c6e3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EA3CA59627C6E3E,
        GROUP_NAME,
        "count_rust_https_github_com_3ea3ca59627c6e3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ea3ca59627c6e3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ea3ca59627c6e3e)]
    fn rust_3ea3ca59627c6e3e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ea3ca59627c6e3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ea3ca59627c6e3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EA3CA59627C6E3E,
        GROUP_NAME,
        "count_rust_https_github_com_3ea3ca59627c6e3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ea3ca59627c6e3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ea3ca59627c6e3e)]
    fn reference_3ea3ca59627c6e3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ea3ca59627c6e3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e7fee316a0bdf74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E7FEE316A0BDF74, GROUP_NAME, "count_rust_w_w_6e7fee316a0bdf74")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e7fee316a0bdf74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e7fee316a0bdf74)]
    fn rust_6e7fee316a0bdf74(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e7fee316a0bdf74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e7fee316a0bdf74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E7FEE316A0BDF74,
        GROUP_NAME,
        "count_rust_w_w_6e7fee316a0bdf74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e7fee316a0bdf74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e7fee316a0bdf74)]
    fn reference_6e7fee316a0bdf74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e7fee316a0bdf74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27aab5e290e7101f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27AAB5E290E7101F,
        GROUP_NAME,
        "count_rust_go_d_d_d_27aab5e290e7101f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27aab5e290e7101f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27aab5e290e7101f)]
    fn rust_27aab5e290e7101f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27aab5e290e7101f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27aab5e290e7101f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27AAB5E290E7101F,
        GROUP_NAME,
        "count_rust_go_d_d_d_27aab5e290e7101f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27aab5e290e7101f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27aab5e290e7101f)]
    fn reference_27aab5e290e7101f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27aab5e290e7101f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_905b6d3291fbffba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_905B6D3291FBFFBA,
        GROUP_NAME,
        "count_rust_file_name_boot_config_905b6d3291fbffba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_905b6d3291fbffba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_905b6d3291fbffba)]
    fn rust_905b6d3291fbffba(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_905b6d3291fbffba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_905b6d3291fbffba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_905B6D3291FBFFBA,
        GROUP_NAME,
        "count_rust_file_name_boot_config_905b6d3291fbffba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_905b6d3291fbffba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_905b6d3291fbffba)]
    fn reference_905b6d3291fbffba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_905b6d3291fbffba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0de67c39480b02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0DE67C39480B02A,
        GROUP_NAME,
        "count_rust_process_exited_with_code_a0de67c39480b02a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0de67c39480b02a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0de67c39480b02a)]
    fn rust_a0de67c39480b02a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0de67c39480b02a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0de67c39480b02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0DE67C39480B02A,
        GROUP_NAME,
        "count_rust_process_exited_with_code_a0de67c39480b02a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0de67c39480b02a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0de67c39480b02a)]
    fn reference_a0de67c39480b02a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0de67c39480b02a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f476746bcb0afaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F476746BCB0AFAA6,
        GROUP_NAME,
        "count_rust_version_d_d_f476746bcb0afaa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f476746bcb0afaa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f476746bcb0afaa6)]
    fn rust_f476746bcb0afaa6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f476746bcb0afaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f476746bcb0afaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F476746BCB0AFAA6,
        GROUP_NAME,
        "count_rust_version_d_d_f476746bcb0afaa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f476746bcb0afaa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f476746bcb0afaa6)]
    fn reference_f476746bcb0afaa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f476746bcb0afaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3410a7c57d50fb48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3410A7C57D50FB48,
        GROUP_NAME,
        "count_rust_enable_w_null_3410a7c57d50fb48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3410a7c57d50fb48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3410a7c57d50fb48)]
    fn rust_3410a7c57d50fb48(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3410a7c57d50fb48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3410a7c57d50fb48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3410A7C57D50FB48,
        GROUP_NAME,
        "count_rust_enable_w_null_3410a7c57d50fb48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3410a7c57d50fb48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3410a7c57d50fb48)]
    fn reference_3410a7c57d50fb48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3410a7c57d50fb48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e551efe3293da74e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E551EFE3293DA74E,
        GROUP_NAME,
        "count_rust_node_name_script_d_e551efe3293da74e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e551efe3293da74e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e551efe3293da74e)]
    fn rust_e551efe3293da74e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e551efe3293da74e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e551efe3293da74e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E551EFE3293DA74E,
        GROUP_NAME,
        "count_rust_node_name_script_d_e551efe3293da74e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e551efe3293da74e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e551efe3293da74e)]
    fn reference_e551efe3293da74e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e551efe3293da74e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfcb0abdbad563b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFCB0ABDBAD563B9,
        GROUP_NAME,
        "count_rust_enforcing_job_modify_index_dfcb0abdbad563b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfcb0abdbad563b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfcb0abdbad563b9)]
    fn rust_dfcb0abdbad563b9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfcb0abdbad563b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfcb0abdbad563b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFCB0ABDBAD563B9,
        GROUP_NAME,
        "count_rust_enforcing_job_modify_index_dfcb0abdbad563b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfcb0abdbad563b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfcb0abdbad563b9)]
    fn reference_dfcb0abdbad563b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfcb0abdbad563b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75672c6df477147a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75672C6DF477147A,
        GROUP_NAME,
        "count_rust_listening_on_https_s_75672c6df477147a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75672c6df477147a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75672c6df477147a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75672c6df477147a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75672c6df477147a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75672c6df477147a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75672c6df477147a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75672c6df477147a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75672c6df477147a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75672c6df477147a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75672c6df477147a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75672c6df477147a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75672c6df477147a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75672c6df477147a)]
    fn rust_75672c6df477147a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75672c6df477147a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75672c6df477147a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75672C6DF477147A,
        GROUP_NAME,
        "count_rust_listening_on_https_s_75672c6df477147a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75672c6df477147a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75672c6df477147a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75672c6df477147a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75672c6df477147a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75672c6df477147a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75672c6df477147a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75672c6df477147a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75672c6df477147a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75672c6df477147a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75672c6df477147a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75672c6df477147a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75672c6df477147a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75672c6df477147a)]
    fn reference_75672c6df477147a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75672c6df477147a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6cc8b62a6ddaa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6CC8B62A6DDAA50,
        GROUP_NAME,
        "count_rust_s_id_copyright_notices_b6cc8b62a6ddaa50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6cc8b62a6ddaa50)]
    fn rust_b6cc8b62a6ddaa50(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6cc8b62a6ddaa50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6cc8b62a6ddaa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6CC8B62A6DDAA50,
        GROUP_NAME,
        "count_rust_s_id_copyright_notices_b6cc8b62a6ddaa50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6cc8b62a6ddaa50)]
    fn reference_b6cc8b62a6ddaa50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6cc8b62a6ddaa50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1f48dd57cb48554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1F48DD57CB48554,
        GROUP_NAME,
        "count_rust_one_of_the_following_d1f48dd57cb48554"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1f48dd57cb48554)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1f48dd57cb48554)]
    fn rust_d1f48dd57cb48554(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1f48dd57cb48554"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1f48dd57cb48554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1F48DD57CB48554,
        GROUP_NAME,
        "count_rust_one_of_the_following_d1f48dd57cb48554"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1f48dd57cb48554)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1f48dd57cb48554)]
    fn reference_d1f48dd57cb48554(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1f48dd57cb48554"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d219b88ae072b8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D219B88AE072B8CC,
        GROUP_NAME,
        "count_rust_pattern_d219b88ae072b8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d219b88ae072b8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d219b88ae072b8cc)]
    fn rust_d219b88ae072b8cc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d219b88ae072b8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d219b88ae072b8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D219B88AE072B8CC,
        GROUP_NAME,
        "count_rust_pattern_d219b88ae072b8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d219b88ae072b8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d219b88ae072b8cc)]
    fn reference_d219b88ae072b8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d219b88ae072b8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4930e0bbe5fb3af0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4930E0BBE5FB3AF0,
        GROUP_NAME,
        "count_rust_killed_process_0_9_4930e0bbe5fb3af0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4930e0bbe5fb3af0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4930e0bbe5fb3af0)]
    fn rust_4930e0bbe5fb3af0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4930e0bbe5fb3af0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4930e0bbe5fb3af0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4930E0BBE5FB3AF0,
        GROUP_NAME,
        "count_rust_killed_process_0_9_4930e0bbe5fb3af0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4930e0bbe5fb3af0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4930e0bbe5fb3af0)]
    fn reference_4930e0bbe5fb3af0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4930e0bbe5fb3af0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b00561f0577675de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B00561F0577675DE,
        GROUP_NAME,
        "count_rust_s_router_handle_a_b00561f0577675de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b00561f0577675de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b00561f0577675de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b00561f0577675de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b00561f0577675de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b00561f0577675de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b00561f0577675de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b00561f0577675de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b00561f0577675de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b00561f0577675de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b00561f0577675de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b00561f0577675de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b00561f0577675de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b00561f0577675de)]
    fn rust_b00561f0577675de(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b00561f0577675de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b00561f0577675de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B00561F0577675DE,
        GROUP_NAME,
        "count_rust_s_router_handle_a_b00561f0577675de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b00561f0577675de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b00561f0577675de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b00561f0577675de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b00561f0577675de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b00561f0577675de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b00561f0577675de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b00561f0577675de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b00561f0577675de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b00561f0577675de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b00561f0577675de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b00561f0577675de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b00561f0577675de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b00561f0577675de)]
    fn reference_b00561f0577675de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b00561f0577675de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0795ca0a507f13a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0795CA0A507F13A0, GROUP_NAME, "count_rust_args_0795ca0a507f13a0")]
    #[bench::empty(args = (0usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0795ca0a507f13a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0795ca0a507f13a0)]
    fn rust_0795ca0a507f13a0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0795ca0a507f13a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0795ca0a507f13a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0795CA0A507F13A0,
        GROUP_NAME,
        "count_rust_args_0795ca0a507f13a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0795ca0a507f13a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0795ca0a507f13a0)]
    fn reference_0795ca0a507f13a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0795ca0a507f13a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e678f450f899ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E678F450F899EF8,
        GROUP_NAME,
        "count_rust_process_running_with_session_2e678f450f899ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e678f450f899ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e678f450f899ef8)]
    fn rust_2e678f450f899ef8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e678f450f899ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e678f450f899ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E678F450F899EF8,
        GROUP_NAME,
        "count_rust_process_running_with_session_2e678f450f899ef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e678f450f899ef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e678f450f899ef8)]
    fn reference_2e678f450f899ef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e678f450f899ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f958e113c60a4a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F958E113C60A4A9,
        GROUP_NAME,
        "count_rust_meta_kubernetes_ingress_labe_3f958e113c60a4a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f958e113c60a4a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f958e113c60a4a9)]
    fn rust_3f958e113c60a4a9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f958e113c60a4a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f958e113c60a4a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F958E113C60A4A9,
        GROUP_NAME,
        "count_rust_meta_kubernetes_ingress_labe_3f958e113c60a4a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f958e113c60a4a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f958e113c60a4a9)]
    fn reference_3f958e113c60a4a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f958e113c60a4a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40e9006d47186546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40E9006D47186546,
        GROUP_NAME,
        "count_rust_algorithm_w_40e9006d47186546"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40e9006d47186546)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40e9006d47186546)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40e9006d47186546)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40e9006d47186546)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40e9006d47186546)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40e9006d47186546)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40e9006d47186546)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40e9006d47186546)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40e9006d47186546)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40e9006d47186546)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40e9006d47186546)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40e9006d47186546)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40e9006d47186546)]
    fn rust_40e9006d47186546(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40e9006d47186546"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40e9006d47186546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40E9006D47186546,
        GROUP_NAME,
        "count_rust_algorithm_w_40e9006d47186546"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40e9006d47186546)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40e9006d47186546)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40e9006d47186546)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40e9006d47186546)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40e9006d47186546)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40e9006d47186546)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40e9006d47186546)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40e9006d47186546)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40e9006d47186546)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40e9006d47186546)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40e9006d47186546)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40e9006d47186546)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40e9006d47186546)]
    fn reference_40e9006d47186546(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40e9006d47186546"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6808129c85171da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6808129C85171DA8,
        GROUP_NAME,
        "count_rust_meta_kubernetes_node_label_6808129c85171da8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6808129c85171da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6808129c85171da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6808129c85171da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6808129c85171da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6808129c85171da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6808129c85171da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6808129c85171da8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6808129c85171da8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6808129c85171da8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6808129c85171da8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6808129c85171da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6808129c85171da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6808129c85171da8)]
    fn rust_6808129c85171da8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6808129c85171da8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6808129c85171da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6808129C85171DA8,
        GROUP_NAME,
        "count_rust_meta_kubernetes_node_label_6808129c85171da8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6808129c85171da8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6808129c85171da8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6808129c85171da8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6808129c85171da8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6808129c85171da8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6808129c85171da8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6808129c85171da8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6808129c85171da8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6808129c85171da8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6808129c85171da8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6808129c85171da8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6808129c85171da8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6808129c85171da8)]
    fn reference_6808129c85171da8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6808129c85171da8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_691b7546eac06b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_691B7546EAC06B77, GROUP_NAME, "count_rust_pid_d_691b7546eac06b77")]
    #[bench::empty(args = (0usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_691b7546eac06b77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_691b7546eac06b77)]
    fn rust_691b7546eac06b77(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_691b7546eac06b77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_691b7546eac06b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_691B7546EAC06B77,
        GROUP_NAME,
        "count_rust_pid_d_691b7546eac06b77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_691b7546eac06b77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_691b7546eac06b77)]
    fn reference_691b7546eac06b77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_691b7546eac06b77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_802808d56b4405d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_802808D56B4405D5,
        GROUP_NAME,
        "count_rust_meta_kubernetes_service_labe_802808d56b4405d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_802808d56b4405d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_802808d56b4405d5)]
    fn rust_802808d56b4405d5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_802808d56b4405d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_802808d56b4405d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_802808D56B4405D5,
        GROUP_NAME,
        "count_rust_meta_kubernetes_service_labe_802808d56b4405d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_802808d56b4405d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_802808d56b4405d5)]
    fn reference_802808d56b4405d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_802808d56b4405d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_946d3a23f985a1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_946D3A23F985A1CE, GROUP_NAME, "count_rust_w_946d3a23f985a1ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_946d3a23f985a1ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_946d3a23f985a1ce)]
    fn rust_946d3a23f985a1ce(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_946d3a23f985a1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_946d3a23f985a1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_946D3A23F985A1CE,
        GROUP_NAME,
        "count_rust_w_946d3a23f985a1ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_946d3a23f985a1ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_946d3a23f985a1ce)]
    fn reference_946d3a23f985a1ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_946d3a23f985a1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7569aec8a96e964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7569AEC8A96E964,
        GROUP_NAME,
        "count_rust_zenodo_a7569aec8a96e964"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7569aec8a96e964)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7569aec8a96e964)]
    fn rust_a7569aec8a96e964(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7569aec8a96e964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7569aec8a96e964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7569AEC8A96E964,
        GROUP_NAME,
        "count_rust_zenodo_a7569aec8a96e964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7569aec8a96e964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7569aec8a96e964)]
    fn reference_a7569aec8a96e964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7569aec8a96e964"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be70832c988175b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE70832C988175B4,
        GROUP_NAME,
        "count_rust_logs_are_available_at_be70832c988175b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be70832c988175b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be70832c988175b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be70832c988175b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be70832c988175b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be70832c988175b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be70832c988175b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be70832c988175b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be70832c988175b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be70832c988175b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be70832c988175b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be70832c988175b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be70832c988175b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be70832c988175b4)]
    fn rust_be70832c988175b4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be70832c988175b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be70832c988175b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE70832C988175B4,
        GROUP_NAME,
        "count_rust_logs_are_available_at_be70832c988175b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be70832c988175b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be70832c988175b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be70832c988175b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be70832c988175b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be70832c988175b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be70832c988175b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be70832c988175b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be70832c988175b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be70832c988175b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be70832c988175b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be70832c988175b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be70832c988175b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be70832c988175b4)]
    fn reference_be70832c988175b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be70832c988175b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf5bf21a02451819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF5BF21A02451819, GROUP_NAME, "count_rust_id_cf5bf21a02451819")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf5bf21a02451819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf5bf21a02451819)]
    fn rust_cf5bf21a02451819(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf5bf21a02451819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf5bf21a02451819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF5BF21A02451819,
        GROUP_NAME,
        "count_rust_id_cf5bf21a02451819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf5bf21a02451819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf5bf21a02451819)]
    fn reference_cf5bf21a02451819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf5bf21a02451819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d349dfdc10d2c1e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D349DFDC10D2C1E5,
        GROUP_NAME,
        "count_rust_releases_tag_d349dfdc10d2c1e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d349dfdc10d2c1e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d349dfdc10d2c1e5)]
    fn rust_d349dfdc10d2c1e5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d349dfdc10d2c1e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d349dfdc10d2c1e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D349DFDC10D2C1E5,
        GROUP_NAME,
        "count_rust_releases_tag_d349dfdc10d2c1e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d349dfdc10d2c1e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d349dfdc10d2c1e5)]
    fn reference_d349dfdc10d2c1e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d349dfdc10d2c1e5"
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
                criterion::BenchmarkId::new(RUST_80E89C7EC3D970EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80e89c7ec3d970ea(regime);
                    bencher.iter(|| rust_80e89c7ec3d970ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80E89C7EC3D970EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80e89c7ec3d970ea(regime);
                    bencher.iter(|| reference_80e89c7ec3d970ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3557262B7246AD80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3557262b7246ad80(regime);
                    bencher.iter(|| rust_3557262b7246ad80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3557262B7246AD80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3557262b7246ad80(regime);
                    bencher.iter(|| reference_3557262b7246ad80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9699B4936412DE97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9699b4936412de97(regime);
                    bencher.iter(|| rust_9699b4936412de97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9699B4936412DE97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9699b4936412de97(regime);
                    bencher.iter(|| reference_9699b4936412de97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B850014D7C522C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b850014d7c522c6d(regime);
                    bencher.iter(|| rust_b850014d7c522c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B850014D7C522C6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b850014d7c522c6d(regime);
                    bencher.iter(|| reference_b850014d7c522c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE0C54C65C5AE0D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be0c54c65c5ae0d5(regime);
                    bencher.iter(|| rust_be0c54c65c5ae0d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE0C54C65C5AE0D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be0c54c65c5ae0d5(regime);
                    bencher.iter(|| reference_be0c54c65c5ae0d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EA3CA59627C6E3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ea3ca59627c6e3e(regime);
                    bencher.iter(|| rust_3ea3ca59627c6e3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EA3CA59627C6E3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ea3ca59627c6e3e(regime);
                    bencher.iter(|| reference_3ea3ca59627c6e3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E7FEE316A0BDF74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e7fee316a0bdf74(regime);
                    bencher.iter(|| rust_6e7fee316a0bdf74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E7FEE316A0BDF74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e7fee316a0bdf74(regime);
                    bencher.iter(|| reference_6e7fee316a0bdf74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27AAB5E290E7101F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27aab5e290e7101f(regime);
                    bencher.iter(|| rust_27aab5e290e7101f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27AAB5E290E7101F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27aab5e290e7101f(regime);
                    bencher.iter(|| reference_27aab5e290e7101f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_905B6D3291FBFFBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_905b6d3291fbffba(regime);
                    bencher.iter(|| rust_905b6d3291fbffba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_905B6D3291FBFFBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_905b6d3291fbffba(regime);
                    bencher.iter(|| reference_905b6d3291fbffba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0DE67C39480B02A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0de67c39480b02a(regime);
                    bencher.iter(|| rust_a0de67c39480b02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0DE67C39480B02A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0de67c39480b02a(regime);
                    bencher.iter(|| reference_a0de67c39480b02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F476746BCB0AFAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f476746bcb0afaa6(regime);
                    bencher.iter(|| rust_f476746bcb0afaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F476746BCB0AFAA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f476746bcb0afaa6(regime);
                    bencher.iter(|| reference_f476746bcb0afaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3410A7C57D50FB48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3410a7c57d50fb48(regime);
                    bencher.iter(|| rust_3410a7c57d50fb48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3410A7C57D50FB48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3410a7c57d50fb48(regime);
                    bencher.iter(|| reference_3410a7c57d50fb48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E551EFE3293DA74E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e551efe3293da74e(regime);
                    bencher.iter(|| rust_e551efe3293da74e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E551EFE3293DA74E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e551efe3293da74e(regime);
                    bencher.iter(|| reference_e551efe3293da74e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFCB0ABDBAD563B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfcb0abdbad563b9(regime);
                    bencher.iter(|| rust_dfcb0abdbad563b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFCB0ABDBAD563B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfcb0abdbad563b9(regime);
                    bencher.iter(|| reference_dfcb0abdbad563b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75672C6DF477147A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75672c6df477147a(regime);
                    bencher.iter(|| rust_75672c6df477147a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75672C6DF477147A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75672c6df477147a(regime);
                    bencher.iter(|| reference_75672c6df477147a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6CC8B62A6DDAA50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6cc8b62a6ddaa50(regime);
                    bencher.iter(|| rust_b6cc8b62a6ddaa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6CC8B62A6DDAA50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6cc8b62a6ddaa50(regime);
                    bencher.iter(|| reference_b6cc8b62a6ddaa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1F48DD57CB48554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1f48dd57cb48554(regime);
                    bencher.iter(|| rust_d1f48dd57cb48554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1F48DD57CB48554.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1f48dd57cb48554(regime);
                    bencher.iter(|| reference_d1f48dd57cb48554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D219B88AE072B8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d219b88ae072b8cc(regime);
                    bencher.iter(|| rust_d219b88ae072b8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D219B88AE072B8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d219b88ae072b8cc(regime);
                    bencher.iter(|| reference_d219b88ae072b8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4930E0BBE5FB3AF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4930e0bbe5fb3af0(regime);
                    bencher.iter(|| rust_4930e0bbe5fb3af0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4930E0BBE5FB3AF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4930e0bbe5fb3af0(regime);
                    bencher.iter(|| reference_4930e0bbe5fb3af0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B00561F0577675DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b00561f0577675de(regime);
                    bencher.iter(|| rust_b00561f0577675de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B00561F0577675DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b00561f0577675de(regime);
                    bencher.iter(|| reference_b00561f0577675de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0795CA0A507F13A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0795ca0a507f13a0(regime);
                    bencher.iter(|| rust_0795ca0a507f13a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0795CA0A507F13A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0795ca0a507f13a0(regime);
                    bencher.iter(|| reference_0795ca0a507f13a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E678F450F899EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e678f450f899ef8(regime);
                    bencher.iter(|| rust_2e678f450f899ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E678F450F899EF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e678f450f899ef8(regime);
                    bencher.iter(|| reference_2e678f450f899ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F958E113C60A4A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f958e113c60a4a9(regime);
                    bencher.iter(|| rust_3f958e113c60a4a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F958E113C60A4A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f958e113c60a4a9(regime);
                    bencher.iter(|| reference_3f958e113c60a4a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40E9006D47186546.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40e9006d47186546(regime);
                    bencher.iter(|| rust_40e9006d47186546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40E9006D47186546.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40e9006d47186546(regime);
                    bencher.iter(|| reference_40e9006d47186546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6808129C85171DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6808129c85171da8(regime);
                    bencher.iter(|| rust_6808129c85171da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6808129C85171DA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6808129c85171da8(regime);
                    bencher.iter(|| reference_6808129c85171da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_691B7546EAC06B77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_691b7546eac06b77(regime);
                    bencher.iter(|| rust_691b7546eac06b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_691B7546EAC06B77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_691b7546eac06b77(regime);
                    bencher.iter(|| reference_691b7546eac06b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_802808D56B4405D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_802808d56b4405d5(regime);
                    bencher.iter(|| rust_802808d56b4405d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_802808D56B4405D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_802808d56b4405d5(regime);
                    bencher.iter(|| reference_802808d56b4405d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_946D3A23F985A1CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_946d3a23f985a1ce(regime);
                    bencher.iter(|| rust_946d3a23f985a1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_946D3A23F985A1CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_946d3a23f985a1ce(regime);
                    bencher.iter(|| reference_946d3a23f985a1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7569AEC8A96E964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7569aec8a96e964(regime);
                    bencher.iter(|| rust_a7569aec8a96e964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7569AEC8A96E964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7569aec8a96e964(regime);
                    bencher.iter(|| reference_a7569aec8a96e964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE70832C988175B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be70832c988175b4(regime);
                    bencher.iter(|| rust_be70832c988175b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE70832C988175B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be70832c988175b4(regime);
                    bencher.iter(|| reference_be70832c988175b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF5BF21A02451819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf5bf21a02451819(regime);
                    bencher.iter(|| rust_cf5bf21a02451819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF5BF21A02451819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf5bf21a02451819(regime);
                    bencher.iter(|| reference_cf5bf21a02451819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D349DFDC10D2C1E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d349dfdc10d2c1e5(regime);
                    bencher.iter(|| rust_d349dfdc10d2c1e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D349DFDC10D2C1E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d349dfdc10d2c1e5(regime);
                    bencher.iter(|| reference_d349dfdc10d2c1e5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_80E89C7EC3D970EA , REFERENCE_80E89C7EC3D970EA , RUST_3557262B7246AD80 , REFERENCE_3557262B7246AD80 , RUST_9699B4936412DE97 , REFERENCE_9699B4936412DE97 , RUST_B850014D7C522C6D , REFERENCE_B850014D7C522C6D , RUST_BE0C54C65C5AE0D5 , REFERENCE_BE0C54C65C5AE0D5 , RUST_3EA3CA59627C6E3E , REFERENCE_3EA3CA59627C6E3E , RUST_6E7FEE316A0BDF74 , REFERENCE_6E7FEE316A0BDF74 , RUST_27AAB5E290E7101F , REFERENCE_27AAB5E290E7101F , RUST_905B6D3291FBFFBA , REFERENCE_905B6D3291FBFFBA , RUST_A0DE67C39480B02A , REFERENCE_A0DE67C39480B02A , RUST_F476746BCB0AFAA6 , REFERENCE_F476746BCB0AFAA6 , RUST_3410A7C57D50FB48 , REFERENCE_3410A7C57D50FB48 , RUST_E551EFE3293DA74E , REFERENCE_E551EFE3293DA74E , RUST_DFCB0ABDBAD563B9 , REFERENCE_DFCB0ABDBAD563B9 , RUST_75672C6DF477147A , REFERENCE_75672C6DF477147A , RUST_B6CC8B62A6DDAA50 , REFERENCE_B6CC8B62A6DDAA50 , RUST_D1F48DD57CB48554 , REFERENCE_D1F48DD57CB48554 , RUST_D219B88AE072B8CC , REFERENCE_D219B88AE072B8CC , RUST_4930E0BBE5FB3AF0 , REFERENCE_4930E0BBE5FB3AF0 , RUST_B00561F0577675DE , REFERENCE_B00561F0577675DE , RUST_0795CA0A507F13A0 , REFERENCE_0795CA0A507F13A0 , RUST_2E678F450F899EF8 , REFERENCE_2E678F450F899EF8 , RUST_3F958E113C60A4A9 , REFERENCE_3F958E113C60A4A9 , RUST_40E9006D47186546 , REFERENCE_40E9006D47186546 , RUST_6808129C85171DA8 , REFERENCE_6808129C85171DA8 , RUST_691B7546EAC06B77 , REFERENCE_691B7546EAC06B77 , RUST_802808D56B4405D5 , REFERENCE_802808D56B4405D5 , RUST_946D3A23F985A1CE , REFERENCE_946D3A23F985A1CE , RUST_A7569AEC8A96E964 , REFERENCE_A7569AEC8A96E964 , RUST_BE70832C988175B4 , REFERENCE_BE70832C988175B4 , RUST_CF5BF21A02451819 , REFERENCE_CF5BF21A02451819 , RUST_D349DFDC10D2C1E5 , REFERENCE_D349DFDC10D2C1E5] , } , } ,);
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
