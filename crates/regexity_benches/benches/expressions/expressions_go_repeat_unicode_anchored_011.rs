//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_011";
regexity::regex!(Native0, "(?m)^nameserver (.*)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?m)^nameserver (.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?m)^created by (.*)\\n\\s+(.*):(\\d+) \\+0x[[:xdigit:]]+$",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?m)^created by (.*)\\n\\s+(.*):(\\d+) \\+0x[[:xdigit:]]+$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?m)^go\\s+([0-9.]+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?m)^go\\s+([0-9.]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?ms)^search\\s+.+$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?ms)^search\\s+.+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?m)^>> begin log \\d+ <<\\n", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?m)^>> begin log \\d+ <<\\n", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?m)^\\[[^]]+\\]", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?m)^\\[[^]]+\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?m)^Message: +\\S+.*$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?m)^Message: +\\S+.*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?m)^Fixes CVE-\\d{4}-\\d+", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?m)^Fixes CVE-\\d{4}-\\d+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?m)^=== RUN\\s*(TestIntegration/\\S*)\\s*$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?m)^=== RUN\\s*(TestIntegration/\\S*)\\s*$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(?m)^@Host:\\s*(.+)\\s*$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(?m)^@Host:\\s*(.+)\\s*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?m)^@tls-sni:\\s*(.+)\\s*$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?m)^@tls-sni:\\s*(.+)\\s*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?m)^@timeout:\\s*(.+)\\s*$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?m)^@timeout:\\s*(.+)\\s*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?m)^>(?:[^\\n]*)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?m)^>(?:[^\\n]*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?m)^APP_URL=.*$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?m)^APP_URL=.*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?m)^@once\\s*$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?m)^@once\\s*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?m)^/\\s*$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?m)^/\\s*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?m)^Fixes (?:golang/go)?#(\\d+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?m)^Fixes (?:golang/go)?#(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\<\\?(.*)\\?\\>", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\<\\?(.*)\\?\\>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?i)\\b(((?:Half-)?SBS))\\b", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?i)\\b(((?:Half-)?SBS))\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b(listen\\s+)(\\d+)(\\s+ssl\\b)", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b(listen\\s+)(\\d+)(\\s+ssl\\b)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\b(listen\\s+\\[::\\]:)(\\d+)(\\s+ssl\\b)",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\b(listen\\s+\\[::\\]:)(\\d+)(\\s+ssl\\b)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\b(ey[a-zA-Z0-9]{34}.ey[a-zA-Z0-9]{154}.[a-zA-Z0-9_-]{43})\\b",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\b(ey[a-zA-Z0-9]{34}.ey[a-zA-Z0-9]{154}.[a-zA-Z0-9_-]{43})\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\b(4\\d{2})\\b", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\b(4\\d{2})\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?i)\\bLANGUAGE\\s+(\\w+)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?i)\\bLANGUAGE\\s+(\\w+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)\\bBearer\\s+[A-Za-z0-9._~+/=-]{16,}",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)\\bBearer\\s+[A-Za-z0-9._~+/=-]{16,}",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)\\bport\\s*[=:]?\\s*\\d{2,5}\\b",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i)\\bport\\s*[=:]?\\s*\\d{2,5}\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)\\bHoja\\s*:?\\s*[A-Z]{0,3}\\s*[-.]?\\s*\\d[\\d.]{2,9}\\b",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)\\bHoja\\s*:?\\s*[A-Z]{0,3}\\s*[-.]?\\s*\\d[\\d.]{2,9}\\b",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\b(?i)ldaps?://[\\S]+\\b", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\b(?i)ldaps?://[\\S]+\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)\\bregistrikood\\s*[:#]?\\s*\\d{8}\\b",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?i)\\bregistrikood\\s*[:#]?\\s*\\d{8}\\b",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)\\bCVR[.\\-\\s]?nr\\.?\\s*:?\\s*\\d{8}\\b",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?i)\\bCVR[.\\-\\s]?nr\\.?\\s*:?\\s*\\d{8}\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?i)\\bpr\\s*#(\\d+)\\b", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?i)\\bpr\\s*#(\\d+)\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)\\bReģistrācijas\\s+numurs\\s*[:#]?\\s*\\d{11}\\b",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?i)\\bReģistrācijas\\s+numurs\\s*[:#]?\\s*\\d{11}\\b",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1697usize,
        id: "9122e0c4ceea1327",
        pattern: "(?m)^nameserver (.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/tta/tta.go",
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
        index: 1695usize,
        id: "5daa758be48947da",
        pattern: "(?m)^created by (.*)\\n\\s+(.*):(\\d+) \\+0x[[:xdigit:]]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/util/naming/from_stack.go",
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
        index: 1696usize,
        id: "5cd5087091641658",
        pattern: "(?m)^go\\s+([0-9.]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/build.go",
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
        index: 1705usize,
        id: "fc69ef27a5ce1eb0",
        pattern: "(?ms)^search\\s+.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/net/dns/resolvd.go",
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
        index: 16371usize,
        id: "17ff1a104d8c5a28",
        pattern: "(?m)^>> begin log \\d+ <<\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mohamedaminemaatoug-art/BIMStreaming/blob/136343c2eef62f3c71695f6596c20bd37b0c5090/.tools/go/src/runtime/debuglog_test.go#L43",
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
        index: 16372usize,
        id: "d4d54d676ad7dc24",
        pattern: "(?m)^\\[[^]]+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mohamedaminemaatoug-art/BIMStreaming/blob/136343c2eef62f3c71695f6596c20bd37b0c5090/.tools/go/src/runtime/debuglog_test.go#L45",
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
        index: 16529usize,
        id: "1094c21323d63ea0",
        pattern: "(?m)^Message: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L15",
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
        index: 16196usize,
        id: "5d4b7a37dc9ca294",
        pattern: "(?m)^Fixes CVE-\\d{4}-\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/build/blob/f316b62ccb11623e56a33090cde1561fb2478334/internal/relui/workflows.go#L1201",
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
        index: 1675usize,
        id: "9fcc92b5041c4c5b",
        pattern: "(?m)^=== RUN\\s*(TestIntegration/\\S*)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/bin/test_independence.go",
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
        index: 1676usize,
        id: "2f7778c56fcaa0e0",
        pattern: "(?m)^@Host:\\s*(.+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/http/request_annotations.go",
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
        index: 1679usize,
        id: "86251d316319ee2a",
        pattern: "(?m)^@tls-sni:\\s*(.+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/http/request_annotations.go",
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
        index: 1678usize,
        id: "e893e77ba2ae12b5",
        pattern: "(?m)^@timeout:\\s*(.+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/http/request_annotations.go",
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
        index: 15820usize,
        id: "9d70f8d32224df42",
        pattern: "(?m)^>(?:[^\\n]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L50",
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
        index: 16211usize,
        id: "4af9dcc57a4a1030",
        pattern: "(?m)^APP_URL=.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/tasima/aktar.go#L1587",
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
        index: 1677usize,
        id: "fae4e819776ea756",
        pattern: "(?m)^@once\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/http/request_annotations.go",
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
        index: 16607usize,
        id: "fc69b8fe941a4c62",
        pattern: "(?m)^/\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/dbint_test.go#L585",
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
        index: 16197usize,
        id: "93e4b284528dd798",
        pattern: "(?m)^Fixes (?:golang/go)?#(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/build/blob/f316b62ccb11623e56a33090cde1561fb2478334/internal/relui/workflows.go#L1202",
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
        index: 6920usize,
        id: "7cc4a63efcb0e114",
        pattern: "\\<\\?(.*)\\?\\>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/fuzz/dataformat/xml.go",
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
        index: 15912usize,
        id: "14471699ec3e1633",
        pattern: "(?i)\\b(((?:Half-)?SBS))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L33",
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
        index: 16476usize,
        id: "958c7d80d8410ed4",
        pattern: "\\b(listen\\s+)(\\d+)(\\s+ssl\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/hostuyg/subdomain.go#L32",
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
        index: 16477usize,
        id: "672251eb97ccc534",
        pattern: "\\b(listen\\s+\\[::\\]:)(\\d+)(\\s+ssl\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/hostuyg/subdomain.go#L33",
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
        index: 16394usize,
        id: "ddf3189bc3d319b2",
        pattern: "\\b(ey[a-zA-Z0-9]{34}.ey[a-zA-Z0-9]{154}.[a-zA-Z0-9_-]{43})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/documo/documo.go#L25",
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
        index: 7577usize,
        id: "c9e96698f89937de",
        pattern: "\\b(4\\d{2})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/tools/pipeline/internal/pkg/github/errors.go",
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
        index: 15866usize,
        id: "982bfb8a08d757f1",
        pattern: "(?i)\\bLANGUAGE\\s+(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L133",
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
        index: 16387usize,
        id: "a453838839ea9b9b",
        pattern: "(?i)\\bBearer\\s+[A-Za-z0-9._~+/=-]{16,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L34",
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
        index: 16492usize,
        id: "e5cc6b30e3ca91ee",
        pattern: "(?i)\\bport\\s*[=:]?\\s*\\d{2,5}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L25",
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
        index: 16285usize,
        id: "3eeaf0b84a0cda99",
        pattern: "(?i)\\bHoja\\s*:?\\s*[A-Z]{0,3}\\s*[-.]?\\s*\\d[\\d.]{2,9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L197",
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
        index: 16634usize,
        id: "ccf4871a0717b9a9",
        pattern: "\\b(?i)ldaps?://[\\S]+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/ldap/ldap.go#L33",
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
        index: 16308usize,
        id: "9efe6a62e367ca64",
        pattern: "(?i)\\bregistrikood\\s*[:#]?\\s*\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L542",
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
        index: 16293usize,
        id: "697a7305ecb92006",
        pattern: "(?i)\\bCVR[.\\-\\s]?nr\\.?\\s*:?\\s*\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L312",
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
        index: 16338usize,
        id: "8cecb7e5932a12e2",
        pattern: "(?i)\\bpr\\s*#(\\d+)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/sybra/app_human_review.go#L168",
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
        index: 16307usize,
        id: "e78160965df0c51d",
        pattern: "(?i)\\bReģistrācijas\\s+numurs\\s*[:#]?\\s*\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L527",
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
    fn setup_rust_9122e0c4ceea1327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9122E0C4CEEA1327,
        GROUP_NAME,
        "count_rust_m_nameserver_9122e0c4ceea1327"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9122e0c4ceea1327)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9122e0c4ceea1327)]
    fn rust_9122e0c4ceea1327(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9122e0c4ceea1327"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9122e0c4ceea1327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9122E0C4CEEA1327,
        GROUP_NAME,
        "count_rust_m_nameserver_9122e0c4ceea1327"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9122e0c4ceea1327)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9122e0c4ceea1327)]
    fn reference_9122e0c4ceea1327(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9122e0c4ceea1327"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5daa758be48947da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DAA758BE48947DA,
        GROUP_NAME,
        "count_rust_m_created_by_n_5daa758be48947da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5daa758be48947da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5daa758be48947da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5daa758be48947da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5daa758be48947da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5daa758be48947da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5daa758be48947da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5daa758be48947da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5daa758be48947da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5daa758be48947da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5daa758be48947da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5daa758be48947da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5daa758be48947da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5daa758be48947da)]
    fn rust_5daa758be48947da(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5daa758be48947da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5daa758be48947da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DAA758BE48947DA,
        GROUP_NAME,
        "count_rust_m_created_by_n_5daa758be48947da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5daa758be48947da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5daa758be48947da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5daa758be48947da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5daa758be48947da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5daa758be48947da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5daa758be48947da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5daa758be48947da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5daa758be48947da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5daa758be48947da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5daa758be48947da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5daa758be48947da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5daa758be48947da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5daa758be48947da)]
    fn reference_5daa758be48947da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5daa758be48947da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cd5087091641658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CD5087091641658,
        GROUP_NAME,
        "count_rust_m_go_s_0_5cd5087091641658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cd5087091641658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cd5087091641658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cd5087091641658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cd5087091641658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cd5087091641658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cd5087091641658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cd5087091641658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cd5087091641658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cd5087091641658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cd5087091641658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cd5087091641658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cd5087091641658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cd5087091641658)]
    fn rust_5cd5087091641658(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cd5087091641658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cd5087091641658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CD5087091641658,
        GROUP_NAME,
        "count_rust_m_go_s_0_5cd5087091641658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cd5087091641658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cd5087091641658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cd5087091641658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cd5087091641658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cd5087091641658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cd5087091641658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cd5087091641658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cd5087091641658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cd5087091641658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cd5087091641658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cd5087091641658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cd5087091641658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cd5087091641658)]
    fn reference_5cd5087091641658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cd5087091641658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc69ef27a5ce1eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC69EF27A5CE1EB0,
        GROUP_NAME,
        "count_rust_ms_search_s_fc69ef27a5ce1eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc69ef27a5ce1eb0)]
    fn rust_fc69ef27a5ce1eb0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc69ef27a5ce1eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc69ef27a5ce1eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC69EF27A5CE1EB0,
        GROUP_NAME,
        "count_rust_ms_search_s_fc69ef27a5ce1eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc69ef27a5ce1eb0)]
    fn reference_fc69ef27a5ce1eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc69ef27a5ce1eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17ff1a104d8c5a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17FF1A104D8C5A28,
        GROUP_NAME,
        "count_rust_m_begin_log_d_17ff1a104d8c5a28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17ff1a104d8c5a28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17ff1a104d8c5a28)]
    fn rust_17ff1a104d8c5a28(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17ff1a104d8c5a28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17ff1a104d8c5a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17FF1A104D8C5A28,
        GROUP_NAME,
        "count_rust_m_begin_log_d_17ff1a104d8c5a28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17ff1a104d8c5a28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17ff1a104d8c5a28)]
    fn reference_17ff1a104d8c5a28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17ff1a104d8c5a28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4d54d676ad7dc24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D4D54D676AD7DC24, GROUP_NAME, "count_rust_m_d4d54d676ad7dc24")]
    #[bench::empty(args = (0usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4d54d676ad7dc24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4d54d676ad7dc24)]
    fn rust_d4d54d676ad7dc24(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4d54d676ad7dc24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4d54d676ad7dc24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4D54D676AD7DC24,
        GROUP_NAME,
        "count_rust_m_d4d54d676ad7dc24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4d54d676ad7dc24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4d54d676ad7dc24)]
    fn reference_d4d54d676ad7dc24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4d54d676ad7dc24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1094c21323d63ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1094C21323D63EA0,
        GROUP_NAME,
        "count_rust_m_message_s_1094c21323d63ea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1094c21323d63ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1094c21323d63ea0)]
    fn rust_1094c21323d63ea0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1094c21323d63ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1094c21323d63ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1094C21323D63EA0,
        GROUP_NAME,
        "count_rust_m_message_s_1094c21323d63ea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1094c21323d63ea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1094c21323d63ea0)]
    fn reference_1094c21323d63ea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1094c21323d63ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d4b7a37dc9ca294(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D4B7A37DC9CA294,
        GROUP_NAME,
        "count_rust_m_fixes_cve_d_5d4b7a37dc9ca294"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d4b7a37dc9ca294)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d4b7a37dc9ca294)]
    fn rust_5d4b7a37dc9ca294(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d4b7a37dc9ca294"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d4b7a37dc9ca294(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D4B7A37DC9CA294,
        GROUP_NAME,
        "count_rust_m_fixes_cve_d_5d4b7a37dc9ca294"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d4b7a37dc9ca294)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d4b7a37dc9ca294)]
    fn reference_5d4b7a37dc9ca294(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d4b7a37dc9ca294"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fcc92b5041c4c5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FCC92B5041C4C5B,
        GROUP_NAME,
        "count_rust_m_run_s_testintegration_9fcc92b5041c4c5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fcc92b5041c4c5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fcc92b5041c4c5b)]
    fn rust_9fcc92b5041c4c5b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fcc92b5041c4c5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fcc92b5041c4c5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FCC92B5041C4C5B,
        GROUP_NAME,
        "count_rust_m_run_s_testintegration_9fcc92b5041c4c5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fcc92b5041c4c5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fcc92b5041c4c5b)]
    fn reference_9fcc92b5041c4c5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fcc92b5041c4c5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f7778c56fcaa0e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F7778C56FCAA0E0,
        GROUP_NAME,
        "count_rust_m_host_s_s_2f7778c56fcaa0e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f7778c56fcaa0e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f7778c56fcaa0e0)]
    fn rust_2f7778c56fcaa0e0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f7778c56fcaa0e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f7778c56fcaa0e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F7778C56FCAA0E0,
        GROUP_NAME,
        "count_rust_m_host_s_s_2f7778c56fcaa0e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f7778c56fcaa0e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f7778c56fcaa0e0)]
    fn reference_2f7778c56fcaa0e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f7778c56fcaa0e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86251d316319ee2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86251D316319EE2A,
        GROUP_NAME,
        "count_rust_m_tls_sni_s_86251d316319ee2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86251d316319ee2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86251d316319ee2a)]
    fn rust_86251d316319ee2a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86251d316319ee2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86251d316319ee2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86251D316319EE2A,
        GROUP_NAME,
        "count_rust_m_tls_sni_s_86251d316319ee2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86251d316319ee2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86251d316319ee2a)]
    fn reference_86251d316319ee2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86251d316319ee2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e893e77ba2ae12b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E893E77BA2AE12B5,
        GROUP_NAME,
        "count_rust_m_timeout_s_s_e893e77ba2ae12b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e893e77ba2ae12b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e893e77ba2ae12b5)]
    fn rust_e893e77ba2ae12b5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e893e77ba2ae12b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e893e77ba2ae12b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E893E77BA2AE12B5,
        GROUP_NAME,
        "count_rust_m_timeout_s_s_e893e77ba2ae12b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e893e77ba2ae12b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e893e77ba2ae12b5)]
    fn reference_e893e77ba2ae12b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e893e77ba2ae12b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d70f8d32224df42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D70F8D32224DF42, GROUP_NAME, "count_rust_m_n_9d70f8d32224df42")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d70f8d32224df42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d70f8d32224df42)]
    fn rust_9d70f8d32224df42(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d70f8d32224df42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d70f8d32224df42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D70F8D32224DF42,
        GROUP_NAME,
        "count_rust_m_n_9d70f8d32224df42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d70f8d32224df42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d70f8d32224df42)]
    fn reference_9d70f8d32224df42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d70f8d32224df42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4af9dcc57a4a1030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AF9DCC57A4A1030,
        GROUP_NAME,
        "count_rust_m_app_url_4af9dcc57a4a1030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4af9dcc57a4a1030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4af9dcc57a4a1030)]
    fn rust_4af9dcc57a4a1030(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4af9dcc57a4a1030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4af9dcc57a4a1030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AF9DCC57A4A1030,
        GROUP_NAME,
        "count_rust_m_app_url_4af9dcc57a4a1030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4af9dcc57a4a1030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4af9dcc57a4a1030)]
    fn reference_4af9dcc57a4a1030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4af9dcc57a4a1030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fae4e819776ea756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAE4E819776EA756,
        GROUP_NAME,
        "count_rust_m_once_s_fae4e819776ea756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fae4e819776ea756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fae4e819776ea756)]
    fn rust_fae4e819776ea756(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fae4e819776ea756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fae4e819776ea756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAE4E819776EA756,
        GROUP_NAME,
        "count_rust_m_once_s_fae4e819776ea756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fae4e819776ea756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fae4e819776ea756)]
    fn reference_fae4e819776ea756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fae4e819776ea756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc69b8fe941a4c62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC69B8FE941A4C62, GROUP_NAME, "count_rust_m_s_fc69b8fe941a4c62")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc69b8fe941a4c62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc69b8fe941a4c62)]
    fn rust_fc69b8fe941a4c62(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc69b8fe941a4c62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc69b8fe941a4c62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC69B8FE941A4C62,
        GROUP_NAME,
        "count_rust_m_s_fc69b8fe941a4c62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc69b8fe941a4c62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc69b8fe941a4c62)]
    fn reference_fc69b8fe941a4c62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc69b8fe941a4c62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93e4b284528dd798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93E4B284528DD798,
        GROUP_NAME,
        "count_rust_m_fixes_golang_go_93e4b284528dd798"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93e4b284528dd798)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93e4b284528dd798)]
    fn rust_93e4b284528dd798(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93e4b284528dd798"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93e4b284528dd798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93E4B284528DD798,
        GROUP_NAME,
        "count_rust_m_fixes_golang_go_93e4b284528dd798"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93e4b284528dd798)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93e4b284528dd798)]
    fn reference_93e4b284528dd798(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93e4b284528dd798"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cc4a63efcb0e114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CC4A63EFCB0E114,
        GROUP_NAME,
        "count_go_pattern_7cc4a63efcb0e114"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cc4a63efcb0e114)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cc4a63efcb0e114)]
    fn native_7cc4a63efcb0e114(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cc4a63efcb0e114"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc4a63efcb0e114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CC4A63EFCB0E114,
        GROUP_NAME,
        "count_rust_pattern_7cc4a63efcb0e114"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc4a63efcb0e114)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc4a63efcb0e114)]
    fn rust_7cc4a63efcb0e114(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc4a63efcb0e114"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc4a63efcb0e114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC4A63EFCB0E114,
        GROUP_NAME,
        "count_rust_pattern_7cc4a63efcb0e114"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc4a63efcb0e114)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc4a63efcb0e114)]
    fn reference_7cc4a63efcb0e114(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc4a63efcb0e114"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14471699ec3e1633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14471699EC3E1633,
        GROUP_NAME,
        "count_rust_i_b_half_sbs_14471699ec3e1633"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14471699ec3e1633)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14471699ec3e1633)]
    fn rust_14471699ec3e1633(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14471699ec3e1633"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14471699ec3e1633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14471699EC3E1633,
        GROUP_NAME,
        "count_rust_i_b_half_sbs_14471699ec3e1633"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14471699ec3e1633)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14471699ec3e1633)]
    fn reference_14471699ec3e1633(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14471699ec3e1633"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_958c7d80d8410ed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_958C7D80D8410ED4,
        GROUP_NAME,
        "count_rust_b_listen_s_d_958c7d80d8410ed4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_958c7d80d8410ed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_958c7d80d8410ed4)]
    fn rust_958c7d80d8410ed4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_958c7d80d8410ed4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_958c7d80d8410ed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_958C7D80D8410ED4,
        GROUP_NAME,
        "count_rust_b_listen_s_d_958c7d80d8410ed4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_958c7d80d8410ed4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_958c7d80d8410ed4)]
    fn reference_958c7d80d8410ed4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_958c7d80d8410ed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_672251eb97ccc534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_672251EB97CCC534,
        GROUP_NAME,
        "count_rust_b_listen_s_d_672251eb97ccc534"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::space_run(args = (8usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::alternating(args = (10usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_672251eb97ccc534)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_672251eb97ccc534)]
    fn rust_672251eb97ccc534(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_672251eb97ccc534"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_672251eb97ccc534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_672251EB97CCC534,
        GROUP_NAME,
        "count_rust_b_listen_s_d_672251eb97ccc534"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_672251eb97ccc534)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_672251eb97ccc534)]
    fn reference_672251eb97ccc534(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_672251eb97ccc534"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddf3189bc3d319b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDF3189BC3D319B2,
        GROUP_NAME,
        "count_rust_b_ey_a_za_ddf3189bc3d319b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddf3189bc3d319b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddf3189bc3d319b2)]
    fn rust_ddf3189bc3d319b2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddf3189bc3d319b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddf3189bc3d319b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDF3189BC3D319B2,
        GROUP_NAME,
        "count_rust_b_ey_a_za_ddf3189bc3d319b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddf3189bc3d319b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddf3189bc3d319b2)]
    fn reference_ddf3189bc3d319b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddf3189bc3d319b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9e96698f89937de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9E96698F89937DE,
        GROUP_NAME,
        "count_rust_b_4_d_2_c9e96698f89937de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9e96698f89937de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9e96698f89937de)]
    fn rust_c9e96698f89937de(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9e96698f89937de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9e96698f89937de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9E96698F89937DE,
        GROUP_NAME,
        "count_rust_b_4_d_2_c9e96698f89937de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9e96698f89937de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9e96698f89937de)]
    fn reference_c9e96698f89937de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9e96698f89937de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_982bfb8a08d757f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_982BFB8A08D757F1,
        GROUP_NAME,
        "count_rust_i_blanguage_s_w_982bfb8a08d757f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_982bfb8a08d757f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_982bfb8a08d757f1)]
    fn rust_982bfb8a08d757f1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_982bfb8a08d757f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_982bfb8a08d757f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_982BFB8A08D757F1,
        GROUP_NAME,
        "count_rust_i_blanguage_s_w_982bfb8a08d757f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_982bfb8a08d757f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_982bfb8a08d757f1)]
    fn reference_982bfb8a08d757f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_982bfb8a08d757f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a453838839ea9b9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A453838839EA9B9B,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_a453838839ea9b9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a453838839ea9b9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a453838839ea9b9b)]
    fn rust_a453838839ea9b9b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a453838839ea9b9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a453838839ea9b9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A453838839EA9B9B,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_a453838839ea9b9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a453838839ea9b9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a453838839ea9b9b)]
    fn reference_a453838839ea9b9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a453838839ea9b9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5cc6b30e3ca91ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5CC6B30E3CA91EE,
        GROUP_NAME,
        "count_rust_i_bport_s_s_e5cc6b30e3ca91ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5cc6b30e3ca91ee)]
    fn rust_e5cc6b30e3ca91ee(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5cc6b30e3ca91ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5cc6b30e3ca91ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5CC6B30E3CA91EE,
        GROUP_NAME,
        "count_rust_i_bport_s_s_e5cc6b30e3ca91ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5cc6b30e3ca91ee)]
    fn reference_e5cc6b30e3ca91ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5cc6b30e3ca91ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eeaf0b84a0cda99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EEAF0B84A0CDA99,
        GROUP_NAME,
        "count_rust_i_bhoja_s_s_3eeaf0b84a0cda99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eeaf0b84a0cda99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eeaf0b84a0cda99)]
    fn rust_3eeaf0b84a0cda99(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eeaf0b84a0cda99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eeaf0b84a0cda99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EEAF0B84A0CDA99,
        GROUP_NAME,
        "count_rust_i_bhoja_s_s_3eeaf0b84a0cda99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eeaf0b84a0cda99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eeaf0b84a0cda99)]
    fn reference_3eeaf0b84a0cda99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eeaf0b84a0cda99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccf4871a0717b9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCF4871A0717B9A9,
        GROUP_NAME,
        "count_rust_b_i_ldaps_s_ccf4871a0717b9a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccf4871a0717b9a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccf4871a0717b9a9)]
    fn rust_ccf4871a0717b9a9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccf4871a0717b9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccf4871a0717b9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCF4871A0717B9A9,
        GROUP_NAME,
        "count_rust_b_i_ldaps_s_ccf4871a0717b9a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccf4871a0717b9a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccf4871a0717b9a9)]
    fn reference_ccf4871a0717b9a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccf4871a0717b9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9efe6a62e367ca64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EFE6A62E367CA64,
        GROUP_NAME,
        "count_rust_i_bregistrikood_s_s_9efe6a62e367ca64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9efe6a62e367ca64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9efe6a62e367ca64)]
    fn rust_9efe6a62e367ca64(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9efe6a62e367ca64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9efe6a62e367ca64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EFE6A62E367CA64,
        GROUP_NAME,
        "count_rust_i_bregistrikood_s_s_9efe6a62e367ca64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9efe6a62e367ca64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9efe6a62e367ca64)]
    fn reference_9efe6a62e367ca64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9efe6a62e367ca64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_697a7305ecb92006(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_697A7305ECB92006,
        GROUP_NAME,
        "count_rust_i_bcvr_s_nr_697a7305ecb92006"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::space_run(args = (8usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::alternating(args = (10usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_697a7305ecb92006)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_697a7305ecb92006)]
    fn rust_697a7305ecb92006(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_697a7305ecb92006"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_697a7305ecb92006(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_697A7305ECB92006,
        GROUP_NAME,
        "count_rust_i_bcvr_s_nr_697a7305ecb92006"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_697a7305ecb92006)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_697a7305ecb92006)]
    fn reference_697a7305ecb92006(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_697a7305ecb92006"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cecb7e5932a12e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CECB7E5932A12E2,
        GROUP_NAME,
        "count_rust_i_bpr_s_d_8cecb7e5932a12e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cecb7e5932a12e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cecb7e5932a12e2)]
    fn rust_8cecb7e5932a12e2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cecb7e5932a12e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cecb7e5932a12e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CECB7E5932A12E2,
        GROUP_NAME,
        "count_rust_i_bpr_s_d_8cecb7e5932a12e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cecb7e5932a12e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cecb7e5932a12e2)]
    fn reference_8cecb7e5932a12e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cecb7e5932a12e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e78160965df0c51d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E78160965DF0C51D,
        GROUP_NAME,
        "count_rust_i_bre_istr_cijas_e78160965df0c51d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e78160965df0c51d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e78160965df0c51d)]
    fn rust_e78160965df0c51d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e78160965df0c51d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e78160965df0c51d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E78160965DF0C51D,
        GROUP_NAME,
        "count_rust_i_bre_istr_cijas_e78160965df0c51d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e78160965df0c51d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e78160965df0c51d)]
    fn reference_e78160965df0c51d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e78160965df0c51d"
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
                criterion::BenchmarkId::new(RUST_9122E0C4CEEA1327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9122e0c4ceea1327(regime);
                    bencher.iter(|| rust_9122e0c4ceea1327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9122E0C4CEEA1327.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9122e0c4ceea1327(regime);
                    bencher.iter(|| reference_9122e0c4ceea1327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DAA758BE48947DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5daa758be48947da(regime);
                    bencher.iter(|| rust_5daa758be48947da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DAA758BE48947DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5daa758be48947da(regime);
                    bencher.iter(|| reference_5daa758be48947da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CD5087091641658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cd5087091641658(regime);
                    bencher.iter(|| rust_5cd5087091641658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CD5087091641658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cd5087091641658(regime);
                    bencher.iter(|| reference_5cd5087091641658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC69EF27A5CE1EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc69ef27a5ce1eb0(regime);
                    bencher.iter(|| rust_fc69ef27a5ce1eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC69EF27A5CE1EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc69ef27a5ce1eb0(regime);
                    bencher.iter(|| reference_fc69ef27a5ce1eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17FF1A104D8C5A28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17ff1a104d8c5a28(regime);
                    bencher.iter(|| rust_17ff1a104d8c5a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17FF1A104D8C5A28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17ff1a104d8c5a28(regime);
                    bencher.iter(|| reference_17ff1a104d8c5a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4D54D676AD7DC24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4d54d676ad7dc24(regime);
                    bencher.iter(|| rust_d4d54d676ad7dc24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4D54D676AD7DC24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4d54d676ad7dc24(regime);
                    bencher.iter(|| reference_d4d54d676ad7dc24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1094C21323D63EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1094c21323d63ea0(regime);
                    bencher.iter(|| rust_1094c21323d63ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1094C21323D63EA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1094c21323d63ea0(regime);
                    bencher.iter(|| reference_1094c21323d63ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D4B7A37DC9CA294.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d4b7a37dc9ca294(regime);
                    bencher.iter(|| rust_5d4b7a37dc9ca294(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D4B7A37DC9CA294.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d4b7a37dc9ca294(regime);
                    bencher.iter(|| reference_5d4b7a37dc9ca294(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FCC92B5041C4C5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fcc92b5041c4c5b(regime);
                    bencher.iter(|| rust_9fcc92b5041c4c5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FCC92B5041C4C5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fcc92b5041c4c5b(regime);
                    bencher.iter(|| reference_9fcc92b5041c4c5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F7778C56FCAA0E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f7778c56fcaa0e0(regime);
                    bencher.iter(|| rust_2f7778c56fcaa0e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F7778C56FCAA0E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f7778c56fcaa0e0(regime);
                    bencher.iter(|| reference_2f7778c56fcaa0e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86251D316319EE2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86251d316319ee2a(regime);
                    bencher.iter(|| rust_86251d316319ee2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86251D316319EE2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86251d316319ee2a(regime);
                    bencher.iter(|| reference_86251d316319ee2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E893E77BA2AE12B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e893e77ba2ae12b5(regime);
                    bencher.iter(|| rust_e893e77ba2ae12b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E893E77BA2AE12B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e893e77ba2ae12b5(regime);
                    bencher.iter(|| reference_e893e77ba2ae12b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D70F8D32224DF42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d70f8d32224df42(regime);
                    bencher.iter(|| rust_9d70f8d32224df42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D70F8D32224DF42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d70f8d32224df42(regime);
                    bencher.iter(|| reference_9d70f8d32224df42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AF9DCC57A4A1030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4af9dcc57a4a1030(regime);
                    bencher.iter(|| rust_4af9dcc57a4a1030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AF9DCC57A4A1030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4af9dcc57a4a1030(regime);
                    bencher.iter(|| reference_4af9dcc57a4a1030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAE4E819776EA756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fae4e819776ea756(regime);
                    bencher.iter(|| rust_fae4e819776ea756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAE4E819776EA756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fae4e819776ea756(regime);
                    bencher.iter(|| reference_fae4e819776ea756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC69B8FE941A4C62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc69b8fe941a4c62(regime);
                    bencher.iter(|| rust_fc69b8fe941a4c62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC69B8FE941A4C62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc69b8fe941a4c62(regime);
                    bencher.iter(|| reference_fc69b8fe941a4c62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93E4B284528DD798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93e4b284528dd798(regime);
                    bencher.iter(|| rust_93e4b284528dd798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93E4B284528DD798.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93e4b284528dd798(regime);
                    bencher.iter(|| reference_93e4b284528dd798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CC4A63EFCB0E114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cc4a63efcb0e114(regime);
                    bencher.iter(|| native_7cc4a63efcb0e114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC4A63EFCB0E114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc4a63efcb0e114(regime);
                    bencher.iter(|| rust_7cc4a63efcb0e114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC4A63EFCB0E114.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc4a63efcb0e114(regime);
                    bencher.iter(|| reference_7cc4a63efcb0e114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14471699EC3E1633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14471699ec3e1633(regime);
                    bencher.iter(|| rust_14471699ec3e1633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14471699EC3E1633.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14471699ec3e1633(regime);
                    bencher.iter(|| reference_14471699ec3e1633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_958C7D80D8410ED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_958c7d80d8410ed4(regime);
                    bencher.iter(|| rust_958c7d80d8410ed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_958C7D80D8410ED4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_958c7d80d8410ed4(regime);
                    bencher.iter(|| reference_958c7d80d8410ed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_672251EB97CCC534.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_672251eb97ccc534(regime);
                    bencher.iter(|| rust_672251eb97ccc534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_672251EB97CCC534.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_672251eb97ccc534(regime);
                    bencher.iter(|| reference_672251eb97ccc534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDF3189BC3D319B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddf3189bc3d319b2(regime);
                    bencher.iter(|| rust_ddf3189bc3d319b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDF3189BC3D319B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddf3189bc3d319b2(regime);
                    bencher.iter(|| reference_ddf3189bc3d319b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9E96698F89937DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9e96698f89937de(regime);
                    bencher.iter(|| rust_c9e96698f89937de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9E96698F89937DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9e96698f89937de(regime);
                    bencher.iter(|| reference_c9e96698f89937de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_982BFB8A08D757F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_982bfb8a08d757f1(regime);
                    bencher.iter(|| rust_982bfb8a08d757f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_982BFB8A08D757F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_982bfb8a08d757f1(regime);
                    bencher.iter(|| reference_982bfb8a08d757f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A453838839EA9B9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a453838839ea9b9b(regime);
                    bencher.iter(|| rust_a453838839ea9b9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A453838839EA9B9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a453838839ea9b9b(regime);
                    bencher.iter(|| reference_a453838839ea9b9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5CC6B30E3CA91EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5cc6b30e3ca91ee(regime);
                    bencher.iter(|| rust_e5cc6b30e3ca91ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5CC6B30E3CA91EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5cc6b30e3ca91ee(regime);
                    bencher.iter(|| reference_e5cc6b30e3ca91ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EEAF0B84A0CDA99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eeaf0b84a0cda99(regime);
                    bencher.iter(|| rust_3eeaf0b84a0cda99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EEAF0B84A0CDA99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eeaf0b84a0cda99(regime);
                    bencher.iter(|| reference_3eeaf0b84a0cda99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCF4871A0717B9A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccf4871a0717b9a9(regime);
                    bencher.iter(|| rust_ccf4871a0717b9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCF4871A0717B9A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccf4871a0717b9a9(regime);
                    bencher.iter(|| reference_ccf4871a0717b9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EFE6A62E367CA64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9efe6a62e367ca64(regime);
                    bencher.iter(|| rust_9efe6a62e367ca64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EFE6A62E367CA64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9efe6a62e367ca64(regime);
                    bencher.iter(|| reference_9efe6a62e367ca64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_697A7305ECB92006.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_697a7305ecb92006(regime);
                    bencher.iter(|| rust_697a7305ecb92006(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_697A7305ECB92006.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_697a7305ecb92006(regime);
                    bencher.iter(|| reference_697a7305ecb92006(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CECB7E5932A12E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cecb7e5932a12e2(regime);
                    bencher.iter(|| rust_8cecb7e5932a12e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CECB7E5932A12E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cecb7e5932a12e2(regime);
                    bencher.iter(|| reference_8cecb7e5932a12e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E78160965DF0C51D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e78160965df0c51d(regime);
                    bencher.iter(|| rust_e78160965df0c51d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E78160965DF0C51D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e78160965df0c51d(regime);
                    bencher.iter(|| reference_e78160965df0c51d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9122E0C4CEEA1327 , REFERENCE_9122E0C4CEEA1327 , RUST_5DAA758BE48947DA , REFERENCE_5DAA758BE48947DA , RUST_5CD5087091641658 , REFERENCE_5CD5087091641658 , RUST_FC69EF27A5CE1EB0 , REFERENCE_FC69EF27A5CE1EB0 , RUST_17FF1A104D8C5A28 , REFERENCE_17FF1A104D8C5A28 , RUST_D4D54D676AD7DC24 , REFERENCE_D4D54D676AD7DC24 , RUST_1094C21323D63EA0 , REFERENCE_1094C21323D63EA0 , RUST_5D4B7A37DC9CA294 , REFERENCE_5D4B7A37DC9CA294 , RUST_9FCC92B5041C4C5B , REFERENCE_9FCC92B5041C4C5B , RUST_2F7778C56FCAA0E0 , REFERENCE_2F7778C56FCAA0E0 , RUST_86251D316319EE2A , REFERENCE_86251D316319EE2A , RUST_E893E77BA2AE12B5 , REFERENCE_E893E77BA2AE12B5 , RUST_9D70F8D32224DF42 , REFERENCE_9D70F8D32224DF42 , RUST_4AF9DCC57A4A1030 , REFERENCE_4AF9DCC57A4A1030 , RUST_FAE4E819776EA756 , REFERENCE_FAE4E819776EA756 , RUST_FC69B8FE941A4C62 , REFERENCE_FC69B8FE941A4C62 , RUST_93E4B284528DD798 , REFERENCE_93E4B284528DD798 , NATIVE_7CC4A63EFCB0E114 , RUST_7CC4A63EFCB0E114 , REFERENCE_7CC4A63EFCB0E114 , RUST_14471699EC3E1633 , REFERENCE_14471699EC3E1633 , RUST_958C7D80D8410ED4 , REFERENCE_958C7D80D8410ED4 , RUST_672251EB97CCC534 , REFERENCE_672251EB97CCC534 , RUST_DDF3189BC3D319B2 , REFERENCE_DDF3189BC3D319B2 , RUST_C9E96698F89937DE , REFERENCE_C9E96698F89937DE , RUST_982BFB8A08D757F1 , REFERENCE_982BFB8A08D757F1 , RUST_A453838839EA9B9B , REFERENCE_A453838839EA9B9B , RUST_E5CC6B30E3CA91EE , REFERENCE_E5CC6B30E3CA91EE , RUST_3EEAF0B84A0CDA99 , REFERENCE_3EEAF0B84A0CDA99 , RUST_CCF4871A0717B9A9 , REFERENCE_CCF4871A0717B9A9 , RUST_9EFE6A62E367CA64 , REFERENCE_9EFE6A62E367CA64 , RUST_697A7305ECB92006 , REFERENCE_697A7305ECB92006 , RUST_8CECB7E5932A12E2 , REFERENCE_8CECB7E5932A12E2 , RUST_E78160965DF0C51D , REFERENCE_E78160965DF0C51D] , } , } ,);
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
