//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_006";
regexity::regex!(
    Native0,
    "^gpg: key ([A-Z0-9]+): public key \"([^\"]+)\" imported$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^gpg: key ([A-Z0-9]+): public key \"([^\"]+)\" imported$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^<p>\\[!([a-zA-Z]+)\\](-|\\+)?[^\\S\\r\\n]?([^\\n]*)\\n?",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^<p>\\[!([a-zA-Z]+)\\](-|\\+)?[^\\S\\r\\n]?([^\\n]*)\\n?",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^blk\\.(\\d+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^blk\\.(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\AX-Ops-Authorization-(\\d+)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\AX-Ops-Authorization-(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^package (\\S+)$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^package (\\S+)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^nomad-(\\d+)$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^nomad-(\\d+)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^:(\\d+)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^:(\\d+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^/([^/]+)$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^/([^/]+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^/(.+)$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^/(.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^ata(\\d+)$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^ata(\\d+)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\/api\\/plugin-proxy\\/([\\w\\-]+)\\/?",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\/api\\/plugin-proxy\\/([\\w\\-]+)\\/?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^lib/([^/]+)/proto/(v\\d+)/(.*)$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^lib/([^/]+)/proto/(v\\d+)/(.*)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^data:(?P<type>.+);base64,(?P<base64>.+)",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^data:(?P<type>.+);base64,(?P<base64>.+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^/([^/]+)/([^/]+)/pull/(\\d+)(.*$)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^/([^/]+)/([^/]+)/pull/(\\d+)(.*$)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^/([^/]+)/([^/]+)/discussions/(\\d+)$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^/([^/]+)/([^/]+)/discussions/(\\d+)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^v(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^v(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^/projects/([^/]+)/locations/([^/]+)/keyRings/([^/]+)/cryptoKeys/([^/]+)/?$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^/projects/([^/]+)/locations/([^/]+)/keyRings/([^/]+)/cryptoKeys/([^/]+)/?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^gopkg\\.in/([^/]+)/([^.]+)\\..*$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^gopkg\\.in/([^/]+)/([^.]+)\\..*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\[([^]]+)\\]", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\[([^]]+)\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^refs/pull/(\\d+)/head$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^refs/pull/(\\d+)/head$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^<(.+)>$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^<(.+)>$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^ref\\((?P<reference>[^\"]+)\\)$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^ref\\((?P<reference>[^\"]+)\\)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^gopkg\\.in/([^.]+)\\..*$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^gopkg\\.in/([^.]+)\\..*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^yob(\\d{4})\\.txt$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^yob(\\d{4})\\.txt$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^  (.*?)\\s+(\\d+)", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^  (.*?)\\s+(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^changed target branch from `(.*?)` to `(.*?)`$",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^changed target branch from `(.*?)` to `(.*?)`$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\[(.*?)\\](.*)$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\[(.*?)\\](.*)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(?s)^---\\n(.*?)\\n---\\n?", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(?s)^---\\n(.*?)\\n---\\n?", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\[\\](.*)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\[\\](.*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^//(\\s*)", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^//(\\s*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^UserShell: (.*)$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^UserShell: (.*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^spec\\.runtimeHandler(.*)$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^spec\\.runtimeHandler(.*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12556usize,
        id: "3b0cfdab3b41ab2e",
        pattern: "^gpg: key ([A-Z0-9]+): public key \"([^\"]+)\" imported$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 10598usize,
        id: "913907c9cf198778",
        pattern: "^<p>\\[!([a-zA-Z]+)\\](-|\\+)?[^\\S\\r\\n]?([^\\n]*)\\n?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/markup/goldmark/blockquotes/blockquotes.go",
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
        index: 15755usize,
        id: "246d62e51b4f32a2",
        pattern: "^blk\\.(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/convert/convert_glmocr.go#L414",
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
        index: 7091usize,
        id: "52ee83b5f14c90a2",
        pattern: "\\AX-Ops-Authorization-(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/chef/auth.go",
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
        index: 16024usize,
        id: "141a21eb27591162",
        pattern: "^package (\\S+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L113",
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
        index: 12739usize,
        id: "2aa858c71940344b",
        pattern: "^nomad-(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/users/dynamic/users.go",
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
        index: 10532usize,
        id: "423a43a3e6f32ac5",
        pattern: "^:(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/traefik/internal.go",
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
        index: 15647usize,
        id: "47327f5bd7b8c5b5",
        pattern: "^/([^/]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/task/encryption.go#L37",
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
        index: 15648usize,
        id: "b65156e2dc7d176c",
        pattern: "^/(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/task/encryption.go#L38",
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
        index: 16127usize,
        id: "ebb3ea3c36880c97",
        pattern: "^ata(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L39",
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
        index: 15636usize,
        id: "f2fa0a79fc541da2",
        pattern: "^\\/api\\/plugin-proxy\\/([\\w\\-]+)\\/?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/plugin_proxy.go#L72",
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
        index: 12697usize,
        id: "bb02d8696276b238",
        pattern: "^lib/([^/]+)/proto/(v\\d+)/(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/cmd/tools/protogen/main.go",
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
        index: 16697usize,
        id: "8203581b541cfde4",
        pattern: "^data:(?P<type>.+);base64,(?P<base64>.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sehindemi-tech/EKS-Memos-Application/blob/d027e1bc915219b48d9e6005bb0fc7cb65f0b57d/app/memos/server/router/api/v1/user_service_converters.go#L74",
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
        index: 10428usize,
        id: "0964f75c9d55bf25",
        pattern: "^/([^/]+)/([^/]+)/pull/(\\d+)(.*$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/shared/finder.go",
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
        index: 10427usize,
        id: "35fb408b2c3d2bd8",
        pattern: "^/([^/]+)/([^/]+)/discussions/(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/discussion/shared/lookup.go",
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
        index: 16578usize,
        id: "bc75002d85a17231",
        pattern: "^v(\\d+)\\.(\\d+)\\.(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hasansino/commit/blob/28521981f3c3264a0523f86f043bf91df8c57f78/pkg/commit/git.go#L805",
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
        index: 15649usize,
        id: "4a565b6a8f8d1bcc",
        pattern: "^/projects/([^/]+)/locations/([^/]+)/keyRings/([^/]+)/cryptoKeys/([^/]+)/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/task/encryption.go#L39",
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
        index: 12551usize,
        id: "ae85022d8f70d53f",
        pattern: "^gopkg\\.in/([^/]+)/([^.]+)\\..*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/golang/mod/parse.go",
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
        index: 11901usize,
        id: "b14849b787624410",
        pattern: "^\\[([^]]+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/net/dns/ini.go",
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
        index: 12821usize,
        id: "6547d832d7cf3d6d",
        pattern: "^refs/pull/(\\d+)/head$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/shared/finder.go",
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
        index: 10564usize,
        id: "9044e7b958e8d987",
        pattern: "^<(.+)>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/doi/link_header.go",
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
        index: 12820usize,
        id: "92f829daf929b903",
        pattern: "^ref\\((?P<reference>[^\"]+)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/code-generator/cmd/defaulter-gen/generators/defaulter.go",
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
        index: 12550usize,
        id: "a62b0b46383ad851",
        pattern: "^gopkg\\.in/([^.]+)\\..*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/golang/mod/parse.go",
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
        index: 16037usize,
        id: "df48046eb2186ec8",
        pattern: "^yob(\\d{4})\\.txt$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mutablelogic/go-pg/blob/e4f2201a715725e36312ef8f1ba251fb5c0c91b3/cmd/example/ingest.go#L22",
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
        index: 8577usize,
        id: "09fadfd7e01e835d",
        pattern: "^  (.*?)\\s+(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/pf/pf.go",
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
        index: 12418usize,
        id: "ab684e519a6392d3",
        pattern: "^changed target branch from `(.*?)` to `(.*?)`$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/migrations/gitlab.go",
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
        index: 11879usize,
        id: "fe09d76f0f4ef2d8",
        pattern: "^\\[(.*?)\\](.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/rc/rcserver/rcserver.go",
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
        index: 15939usize,
        id: "9d373a9cb5aa5a9d",
        pattern: "(?s)^---\\n(.*?)\\n---\\n?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/luizarnoldch/arnold-skills-laboratory/blob/fefaaf5babb850d7d3701e72462dbbfdd7e1a0d9/lab-go/internal/skillmd/skillmd.go#L14",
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
        index: 16029usize,
        id: "1ae42ee3cfa532e8",
        pattern: "^\\[\\](.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L207",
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
        index: 10441usize,
        id: "bff6241248c52abd",
        pattern: "^//(\\s*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/golinters/nolintlint/internal/nolintlint.go",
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
        index: 16408usize,
        id: "5639cc472d8fca6b",
        pattern: "^UserShell: (.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wavetermdev/waveterm/blob/a4447c1563b2df285ab89e76c82f91e1a1a49c1e/pkg/util/shellutil/shellutil.go#L63",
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
        index: 12852usize,
        id: "a16a82f17db9e309",
        pattern: "^spec\\.runtimeHandler(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/node/validation/validation.go",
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
    fn setup_rust_3b0cfdab3b41ab2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B0CFDAB3B41AB2E,
        GROUP_NAME,
        "count_rust_gpg_key_a_z0_3b0cfdab3b41ab2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b0cfdab3b41ab2e)]
    fn rust_3b0cfdab3b41ab2e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b0cfdab3b41ab2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b0cfdab3b41ab2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B0CFDAB3B41AB2E,
        GROUP_NAME,
        "count_rust_gpg_key_a_z0_3b0cfdab3b41ab2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b0cfdab3b41ab2e)]
    fn reference_3b0cfdab3b41ab2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b0cfdab3b41ab2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_913907c9cf198778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_913907C9CF198778,
        GROUP_NAME,
        "count_rust_p_a_za_z_913907c9cf198778"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_913907c9cf198778)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_913907c9cf198778)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_913907c9cf198778)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_913907c9cf198778)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_913907c9cf198778)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_913907c9cf198778)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_913907c9cf198778)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_913907c9cf198778)]
    #[bench::space_run(args = (8usize), setup = setup_rust_913907c9cf198778)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_913907c9cf198778)]
    #[bench::alternating(args = (10usize), setup = setup_rust_913907c9cf198778)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_913907c9cf198778)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_913907c9cf198778)]
    fn rust_913907c9cf198778(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_913907c9cf198778"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_913907c9cf198778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_913907C9CF198778,
        GROUP_NAME,
        "count_rust_p_a_za_z_913907c9cf198778"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_913907c9cf198778)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_913907c9cf198778)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_913907c9cf198778)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_913907c9cf198778)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_913907c9cf198778)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_913907c9cf198778)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_913907c9cf198778)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_913907c9cf198778)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_913907c9cf198778)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_913907c9cf198778)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_913907c9cf198778)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_913907c9cf198778)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_913907c9cf198778)]
    fn reference_913907c9cf198778(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_913907c9cf198778"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_246d62e51b4f32a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_246D62E51B4F32A2, GROUP_NAME, "count_rust_blk_d_246d62e51b4f32a2")]
    #[bench::empty(args = (0usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_246d62e51b4f32a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_246d62e51b4f32a2)]
    fn rust_246d62e51b4f32a2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_246d62e51b4f32a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_246d62e51b4f32a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_246D62E51B4F32A2,
        GROUP_NAME,
        "count_rust_blk_d_246d62e51b4f32a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_246d62e51b4f32a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_246d62e51b4f32a2)]
    fn reference_246d62e51b4f32a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_246d62e51b4f32a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52ee83b5f14c90a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52EE83B5F14C90A2,
        GROUP_NAME,
        "count_rust_ax_ops_authorization_d_52ee83b5f14c90a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52ee83b5f14c90a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52ee83b5f14c90a2)]
    fn rust_52ee83b5f14c90a2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52ee83b5f14c90a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52ee83b5f14c90a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52EE83B5F14C90A2,
        GROUP_NAME,
        "count_rust_ax_ops_authorization_d_52ee83b5f14c90a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52ee83b5f14c90a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52ee83b5f14c90a2)]
    fn reference_52ee83b5f14c90a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52ee83b5f14c90a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_141a21eb27591162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_141A21EB27591162,
        GROUP_NAME,
        "count_rust_package_s_141a21eb27591162"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_141a21eb27591162)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_141a21eb27591162)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_141a21eb27591162)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_141a21eb27591162)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_141a21eb27591162)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_141a21eb27591162)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_141a21eb27591162)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_141a21eb27591162)]
    #[bench::space_run(args = (8usize), setup = setup_rust_141a21eb27591162)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_141a21eb27591162)]
    #[bench::alternating(args = (10usize), setup = setup_rust_141a21eb27591162)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_141a21eb27591162)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_141a21eb27591162)]
    fn rust_141a21eb27591162(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_141a21eb27591162"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_141a21eb27591162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_141A21EB27591162,
        GROUP_NAME,
        "count_rust_package_s_141a21eb27591162"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_141a21eb27591162)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_141a21eb27591162)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_141a21eb27591162)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_141a21eb27591162)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_141a21eb27591162)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_141a21eb27591162)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_141a21eb27591162)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_141a21eb27591162)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_141a21eb27591162)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_141a21eb27591162)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_141a21eb27591162)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_141a21eb27591162)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_141a21eb27591162)]
    fn reference_141a21eb27591162(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_141a21eb27591162"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2aa858c71940344b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AA858C71940344B,
        GROUP_NAME,
        "count_rust_nomad_d_2aa858c71940344b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2aa858c71940344b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2aa858c71940344b)]
    fn rust_2aa858c71940344b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2aa858c71940344b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2aa858c71940344b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AA858C71940344B,
        GROUP_NAME,
        "count_rust_nomad_d_2aa858c71940344b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2aa858c71940344b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2aa858c71940344b)]
    fn reference_2aa858c71940344b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2aa858c71940344b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_423a43a3e6f32ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_423A43A3E6F32AC5, GROUP_NAME, "count_rust_d_423a43a3e6f32ac5")]
    #[bench::empty(args = (0usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_423a43a3e6f32ac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_423a43a3e6f32ac5)]
    fn rust_423a43a3e6f32ac5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_423a43a3e6f32ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_423a43a3e6f32ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_423A43A3E6F32AC5,
        GROUP_NAME,
        "count_rust_d_423a43a3e6f32ac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_423a43a3e6f32ac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_423a43a3e6f32ac5)]
    fn reference_423a43a3e6f32ac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_423a43a3e6f32ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47327f5bd7b8c5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47327F5BD7B8C5B5,
        GROUP_NAME,
        "count_rust_pattern_47327f5bd7b8c5b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47327f5bd7b8c5b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47327f5bd7b8c5b5)]
    fn rust_47327f5bd7b8c5b5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47327f5bd7b8c5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47327f5bd7b8c5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47327F5BD7B8C5B5,
        GROUP_NAME,
        "count_rust_pattern_47327f5bd7b8c5b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47327f5bd7b8c5b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47327f5bd7b8c5b5)]
    fn reference_47327f5bd7b8c5b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47327f5bd7b8c5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b65156e2dc7d176c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B65156E2DC7D176C,
        GROUP_NAME,
        "count_rust_pattern_b65156e2dc7d176c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b65156e2dc7d176c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b65156e2dc7d176c)]
    fn rust_b65156e2dc7d176c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b65156e2dc7d176c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b65156e2dc7d176c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B65156E2DC7D176C,
        GROUP_NAME,
        "count_rust_pattern_b65156e2dc7d176c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b65156e2dc7d176c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b65156e2dc7d176c)]
    fn reference_b65156e2dc7d176c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b65156e2dc7d176c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebb3ea3c36880c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBB3EA3C36880C97, GROUP_NAME, "count_rust_ata_d_ebb3ea3c36880c97")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebb3ea3c36880c97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebb3ea3c36880c97)]
    fn rust_ebb3ea3c36880c97(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebb3ea3c36880c97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebb3ea3c36880c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBB3EA3C36880C97,
        GROUP_NAME,
        "count_rust_ata_d_ebb3ea3c36880c97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebb3ea3c36880c97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebb3ea3c36880c97)]
    fn reference_ebb3ea3c36880c97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebb3ea3c36880c97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2fa0a79fc541da2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2FA0A79FC541DA2,
        GROUP_NAME,
        "count_rust_api_plugin_proxy_w_f2fa0a79fc541da2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2fa0a79fc541da2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2fa0a79fc541da2)]
    fn rust_f2fa0a79fc541da2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2fa0a79fc541da2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2fa0a79fc541da2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2FA0A79FC541DA2,
        GROUP_NAME,
        "count_rust_api_plugin_proxy_w_f2fa0a79fc541da2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2fa0a79fc541da2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2fa0a79fc541da2)]
    fn reference_f2fa0a79fc541da2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2fa0a79fc541da2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb02d8696276b238(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB02D8696276B238,
        GROUP_NAME,
        "count_rust_lib_proto_v_d_bb02d8696276b238"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb02d8696276b238)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb02d8696276b238)]
    fn rust_bb02d8696276b238(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb02d8696276b238"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb02d8696276b238(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB02D8696276B238,
        GROUP_NAME,
        "count_rust_lib_proto_v_d_bb02d8696276b238"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb02d8696276b238)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb02d8696276b238)]
    fn reference_bb02d8696276b238(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb02d8696276b238"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8203581b541cfde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8203581B541CFDE4,
        GROUP_NAME,
        "count_rust_data_p_type_base64_8203581b541cfde4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8203581b541cfde4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8203581b541cfde4)]
    fn rust_8203581b541cfde4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8203581b541cfde4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8203581b541cfde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8203581B541CFDE4,
        GROUP_NAME,
        "count_rust_data_p_type_base64_8203581b541cfde4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8203581b541cfde4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8203581b541cfde4)]
    fn reference_8203581b541cfde4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8203581b541cfde4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0964f75c9d55bf25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0964F75C9D55BF25,
        GROUP_NAME,
        "count_rust_pull_d_0964f75c9d55bf25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0964f75c9d55bf25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0964f75c9d55bf25)]
    fn rust_0964f75c9d55bf25(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0964f75c9d55bf25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0964f75c9d55bf25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0964F75C9D55BF25,
        GROUP_NAME,
        "count_rust_pull_d_0964f75c9d55bf25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0964f75c9d55bf25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0964f75c9d55bf25)]
    fn reference_0964f75c9d55bf25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0964f75c9d55bf25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35fb408b2c3d2bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35FB408B2C3D2BD8,
        GROUP_NAME,
        "count_rust_discussions_d_35fb408b2c3d2bd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35fb408b2c3d2bd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35fb408b2c3d2bd8)]
    fn rust_35fb408b2c3d2bd8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35fb408b2c3d2bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35fb408b2c3d2bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35FB408B2C3D2BD8,
        GROUP_NAME,
        "count_rust_discussions_d_35fb408b2c3d2bd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35fb408b2c3d2bd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35fb408b2c3d2bd8)]
    fn reference_35fb408b2c3d2bd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35fb408b2c3d2bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc75002d85a17231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC75002D85A17231,
        GROUP_NAME,
        "count_rust_v_d_d_d_bc75002d85a17231"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc75002d85a17231)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc75002d85a17231)]
    fn rust_bc75002d85a17231(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc75002d85a17231"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc75002d85a17231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC75002D85A17231,
        GROUP_NAME,
        "count_rust_v_d_d_d_bc75002d85a17231"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc75002d85a17231)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc75002d85a17231)]
    fn reference_bc75002d85a17231(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc75002d85a17231"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a565b6a8f8d1bcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A565B6A8F8D1BCC,
        GROUP_NAME,
        "count_rust_projects_locations_keyrings_4a565b6a8f8d1bcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a565b6a8f8d1bcc)]
    fn rust_4a565b6a8f8d1bcc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a565b6a8f8d1bcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a565b6a8f8d1bcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A565B6A8F8D1BCC,
        GROUP_NAME,
        "count_rust_projects_locations_keyrings_4a565b6a8f8d1bcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a565b6a8f8d1bcc)]
    fn reference_4a565b6a8f8d1bcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a565b6a8f8d1bcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae85022d8f70d53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE85022D8F70D53F,
        GROUP_NAME,
        "count_rust_gopkg_in_ae85022d8f70d53f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae85022d8f70d53f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae85022d8f70d53f)]
    fn rust_ae85022d8f70d53f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae85022d8f70d53f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae85022d8f70d53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE85022D8F70D53F,
        GROUP_NAME,
        "count_rust_gopkg_in_ae85022d8f70d53f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae85022d8f70d53f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae85022d8f70d53f)]
    fn reference_ae85022d8f70d53f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae85022d8f70d53f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b14849b787624410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B14849B787624410,
        GROUP_NAME,
        "count_rust_pattern_b14849b787624410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b14849b787624410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b14849b787624410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b14849b787624410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b14849b787624410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b14849b787624410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b14849b787624410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b14849b787624410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b14849b787624410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b14849b787624410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b14849b787624410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b14849b787624410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b14849b787624410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b14849b787624410)]
    fn rust_b14849b787624410(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b14849b787624410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b14849b787624410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B14849B787624410,
        GROUP_NAME,
        "count_rust_pattern_b14849b787624410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b14849b787624410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b14849b787624410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b14849b787624410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b14849b787624410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b14849b787624410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b14849b787624410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b14849b787624410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b14849b787624410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b14849b787624410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b14849b787624410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b14849b787624410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b14849b787624410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b14849b787624410)]
    fn reference_b14849b787624410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b14849b787624410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6547d832d7cf3d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6547D832D7CF3D6D,
        GROUP_NAME,
        "count_rust_refs_pull_d_head_6547d832d7cf3d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6547d832d7cf3d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6547d832d7cf3d6d)]
    fn rust_6547d832d7cf3d6d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6547d832d7cf3d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6547d832d7cf3d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6547D832D7CF3D6D,
        GROUP_NAME,
        "count_rust_refs_pull_d_head_6547d832d7cf3d6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6547d832d7cf3d6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6547d832d7cf3d6d)]
    fn reference_6547d832d7cf3d6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6547d832d7cf3d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9044e7b958e8d987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9044E7B958E8D987,
        GROUP_NAME,
        "count_rust_pattern_9044e7b958e8d987"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9044e7b958e8d987)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9044e7b958e8d987)]
    fn rust_9044e7b958e8d987(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9044e7b958e8d987"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9044e7b958e8d987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9044E7B958E8D987,
        GROUP_NAME,
        "count_rust_pattern_9044e7b958e8d987"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9044e7b958e8d987)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9044e7b958e8d987)]
    fn reference_9044e7b958e8d987(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9044e7b958e8d987"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92f829daf929b903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92F829DAF929B903,
        GROUP_NAME,
        "count_rust_ref_p_reference_92f829daf929b903"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92f829daf929b903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92f829daf929b903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92f829daf929b903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92f829daf929b903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92f829daf929b903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92f829daf929b903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92f829daf929b903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92f829daf929b903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92f829daf929b903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92f829daf929b903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92f829daf929b903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92f829daf929b903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92f829daf929b903)]
    fn rust_92f829daf929b903(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92f829daf929b903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92f829daf929b903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92F829DAF929B903,
        GROUP_NAME,
        "count_rust_ref_p_reference_92f829daf929b903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92f829daf929b903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92f829daf929b903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92f829daf929b903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92f829daf929b903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92f829daf929b903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92f829daf929b903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92f829daf929b903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92f829daf929b903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92f829daf929b903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92f829daf929b903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92f829daf929b903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92f829daf929b903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92f829daf929b903)]
    fn reference_92f829daf929b903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92f829daf929b903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a62b0b46383ad851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A62B0B46383AD851,
        GROUP_NAME,
        "count_rust_gopkg_in_a62b0b46383ad851"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a62b0b46383ad851)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a62b0b46383ad851)]
    fn rust_a62b0b46383ad851(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a62b0b46383ad851"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a62b0b46383ad851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A62B0B46383AD851,
        GROUP_NAME,
        "count_rust_gopkg_in_a62b0b46383ad851"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a62b0b46383ad851)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a62b0b46383ad851)]
    fn reference_a62b0b46383ad851(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a62b0b46383ad851"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df48046eb2186ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF48046EB2186EC8,
        GROUP_NAME,
        "count_rust_yob_d_4_txt_df48046eb2186ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df48046eb2186ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df48046eb2186ec8)]
    fn rust_df48046eb2186ec8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df48046eb2186ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df48046eb2186ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF48046EB2186EC8,
        GROUP_NAME,
        "count_rust_yob_d_4_txt_df48046eb2186ec8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df48046eb2186ec8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df48046eb2186ec8)]
    fn reference_df48046eb2186ec8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df48046eb2186ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09fadfd7e01e835d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09FADFD7E01E835D, GROUP_NAME, "count_rust_s_d_09fadfd7e01e835d")]
    #[bench::empty(args = (0usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09fadfd7e01e835d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09fadfd7e01e835d)]
    fn rust_09fadfd7e01e835d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09fadfd7e01e835d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09fadfd7e01e835d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09FADFD7E01E835D,
        GROUP_NAME,
        "count_rust_s_d_09fadfd7e01e835d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09fadfd7e01e835d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09fadfd7e01e835d)]
    fn reference_09fadfd7e01e835d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09fadfd7e01e835d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab684e519a6392d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB684E519A6392D3,
        GROUP_NAME,
        "count_rust_changed_target_branch_from_ab684e519a6392d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab684e519a6392d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab684e519a6392d3)]
    fn rust_ab684e519a6392d3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab684e519a6392d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab684e519a6392d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB684E519A6392D3,
        GROUP_NAME,
        "count_rust_changed_target_branch_from_ab684e519a6392d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab684e519a6392d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab684e519a6392d3)]
    fn reference_ab684e519a6392d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab684e519a6392d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe09d76f0f4ef2d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE09D76F0F4EF2D8,
        GROUP_NAME,
        "count_rust_pattern_fe09d76f0f4ef2d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe09d76f0f4ef2d8)]
    fn rust_fe09d76f0f4ef2d8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe09d76f0f4ef2d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe09d76f0f4ef2d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE09D76F0F4EF2D8,
        GROUP_NAME,
        "count_rust_pattern_fe09d76f0f4ef2d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe09d76f0f4ef2d8)]
    fn reference_fe09d76f0f4ef2d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe09d76f0f4ef2d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d373a9cb5aa5a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D373A9CB5AA5A9D,
        GROUP_NAME,
        "count_rust_s_n_n_n_9d373a9cb5aa5a9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d373a9cb5aa5a9d)]
    fn rust_9d373a9cb5aa5a9d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d373a9cb5aa5a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d373a9cb5aa5a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D373A9CB5AA5A9D,
        GROUP_NAME,
        "count_rust_s_n_n_n_9d373a9cb5aa5a9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d373a9cb5aa5a9d)]
    fn reference_9d373a9cb5aa5a9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d373a9cb5aa5a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ae42ee3cfa532e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AE42EE3CFA532E8,
        GROUP_NAME,
        "count_rust_pattern_1ae42ee3cfa532e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ae42ee3cfa532e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ae42ee3cfa532e8)]
    fn rust_1ae42ee3cfa532e8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ae42ee3cfa532e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ae42ee3cfa532e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AE42EE3CFA532E8,
        GROUP_NAME,
        "count_rust_pattern_1ae42ee3cfa532e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ae42ee3cfa532e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ae42ee3cfa532e8)]
    fn reference_1ae42ee3cfa532e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ae42ee3cfa532e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bff6241248c52abd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BFF6241248C52ABD, GROUP_NAME, "count_rust_s_bff6241248c52abd")]
    #[bench::empty(args = (0usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bff6241248c52abd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bff6241248c52abd)]
    fn rust_bff6241248c52abd(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bff6241248c52abd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bff6241248c52abd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFF6241248C52ABD,
        GROUP_NAME,
        "count_rust_s_bff6241248c52abd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bff6241248c52abd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bff6241248c52abd)]
    fn reference_bff6241248c52abd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bff6241248c52abd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5639cc472d8fca6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5639CC472D8FCA6B,
        GROUP_NAME,
        "count_rust_usershell_5639cc472d8fca6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5639cc472d8fca6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5639cc472d8fca6b)]
    fn rust_5639cc472d8fca6b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5639cc472d8fca6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5639cc472d8fca6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5639CC472D8FCA6B,
        GROUP_NAME,
        "count_rust_usershell_5639cc472d8fca6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5639cc472d8fca6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5639cc472d8fca6b)]
    fn reference_5639cc472d8fca6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5639cc472d8fca6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a16a82f17db9e309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A16A82F17DB9E309,
        GROUP_NAME,
        "count_rust_spec_runtimehandler_a16a82f17db9e309"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a16a82f17db9e309)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a16a82f17db9e309)]
    fn rust_a16a82f17db9e309(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a16a82f17db9e309"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a16a82f17db9e309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A16A82F17DB9E309,
        GROUP_NAME,
        "count_rust_spec_runtimehandler_a16a82f17db9e309"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a16a82f17db9e309)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a16a82f17db9e309)]
    fn reference_a16a82f17db9e309(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a16a82f17db9e309"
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
                criterion::BenchmarkId::new(RUST_3B0CFDAB3B41AB2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b0cfdab3b41ab2e(regime);
                    bencher.iter(|| rust_3b0cfdab3b41ab2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B0CFDAB3B41AB2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b0cfdab3b41ab2e(regime);
                    bencher.iter(|| reference_3b0cfdab3b41ab2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_913907C9CF198778.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_913907c9cf198778(regime);
                    bencher.iter(|| rust_913907c9cf198778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_913907C9CF198778.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_913907c9cf198778(regime);
                    bencher.iter(|| reference_913907c9cf198778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_246D62E51B4F32A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_246d62e51b4f32a2(regime);
                    bencher.iter(|| rust_246d62e51b4f32a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_246D62E51B4F32A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_246d62e51b4f32a2(regime);
                    bencher.iter(|| reference_246d62e51b4f32a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52EE83B5F14C90A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52ee83b5f14c90a2(regime);
                    bencher.iter(|| rust_52ee83b5f14c90a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52EE83B5F14C90A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52ee83b5f14c90a2(regime);
                    bencher.iter(|| reference_52ee83b5f14c90a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_141A21EB27591162.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_141a21eb27591162(regime);
                    bencher.iter(|| rust_141a21eb27591162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_141A21EB27591162.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_141a21eb27591162(regime);
                    bencher.iter(|| reference_141a21eb27591162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AA858C71940344B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2aa858c71940344b(regime);
                    bencher.iter(|| rust_2aa858c71940344b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AA858C71940344B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2aa858c71940344b(regime);
                    bencher.iter(|| reference_2aa858c71940344b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_423A43A3E6F32AC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_423a43a3e6f32ac5(regime);
                    bencher.iter(|| rust_423a43a3e6f32ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_423A43A3E6F32AC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_423a43a3e6f32ac5(regime);
                    bencher.iter(|| reference_423a43a3e6f32ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47327F5BD7B8C5B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47327f5bd7b8c5b5(regime);
                    bencher.iter(|| rust_47327f5bd7b8c5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47327F5BD7B8C5B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47327f5bd7b8c5b5(regime);
                    bencher.iter(|| reference_47327f5bd7b8c5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B65156E2DC7D176C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b65156e2dc7d176c(regime);
                    bencher.iter(|| rust_b65156e2dc7d176c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B65156E2DC7D176C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b65156e2dc7d176c(regime);
                    bencher.iter(|| reference_b65156e2dc7d176c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBB3EA3C36880C97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebb3ea3c36880c97(regime);
                    bencher.iter(|| rust_ebb3ea3c36880c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBB3EA3C36880C97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebb3ea3c36880c97(regime);
                    bencher.iter(|| reference_ebb3ea3c36880c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2FA0A79FC541DA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2fa0a79fc541da2(regime);
                    bencher.iter(|| rust_f2fa0a79fc541da2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2FA0A79FC541DA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2fa0a79fc541da2(regime);
                    bencher.iter(|| reference_f2fa0a79fc541da2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB02D8696276B238.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb02d8696276b238(regime);
                    bencher.iter(|| rust_bb02d8696276b238(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB02D8696276B238.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb02d8696276b238(regime);
                    bencher.iter(|| reference_bb02d8696276b238(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8203581B541CFDE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8203581b541cfde4(regime);
                    bencher.iter(|| rust_8203581b541cfde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8203581B541CFDE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8203581b541cfde4(regime);
                    bencher.iter(|| reference_8203581b541cfde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0964F75C9D55BF25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0964f75c9d55bf25(regime);
                    bencher.iter(|| rust_0964f75c9d55bf25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0964F75C9D55BF25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0964f75c9d55bf25(regime);
                    bencher.iter(|| reference_0964f75c9d55bf25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35FB408B2C3D2BD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35fb408b2c3d2bd8(regime);
                    bencher.iter(|| rust_35fb408b2c3d2bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35FB408B2C3D2BD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35fb408b2c3d2bd8(regime);
                    bencher.iter(|| reference_35fb408b2c3d2bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC75002D85A17231.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc75002d85a17231(regime);
                    bencher.iter(|| rust_bc75002d85a17231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC75002D85A17231.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc75002d85a17231(regime);
                    bencher.iter(|| reference_bc75002d85a17231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A565B6A8F8D1BCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a565b6a8f8d1bcc(regime);
                    bencher.iter(|| rust_4a565b6a8f8d1bcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A565B6A8F8D1BCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a565b6a8f8d1bcc(regime);
                    bencher.iter(|| reference_4a565b6a8f8d1bcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE85022D8F70D53F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae85022d8f70d53f(regime);
                    bencher.iter(|| rust_ae85022d8f70d53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE85022D8F70D53F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae85022d8f70d53f(regime);
                    bencher.iter(|| reference_ae85022d8f70d53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B14849B787624410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b14849b787624410(regime);
                    bencher.iter(|| rust_b14849b787624410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B14849B787624410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b14849b787624410(regime);
                    bencher.iter(|| reference_b14849b787624410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6547D832D7CF3D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6547d832d7cf3d6d(regime);
                    bencher.iter(|| rust_6547d832d7cf3d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6547D832D7CF3D6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6547d832d7cf3d6d(regime);
                    bencher.iter(|| reference_6547d832d7cf3d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9044E7B958E8D987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9044e7b958e8d987(regime);
                    bencher.iter(|| rust_9044e7b958e8d987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9044E7B958E8D987.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9044e7b958e8d987(regime);
                    bencher.iter(|| reference_9044e7b958e8d987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92F829DAF929B903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92f829daf929b903(regime);
                    bencher.iter(|| rust_92f829daf929b903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92F829DAF929B903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92f829daf929b903(regime);
                    bencher.iter(|| reference_92f829daf929b903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A62B0B46383AD851.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a62b0b46383ad851(regime);
                    bencher.iter(|| rust_a62b0b46383ad851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A62B0B46383AD851.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a62b0b46383ad851(regime);
                    bencher.iter(|| reference_a62b0b46383ad851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF48046EB2186EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df48046eb2186ec8(regime);
                    bencher.iter(|| rust_df48046eb2186ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF48046EB2186EC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df48046eb2186ec8(regime);
                    bencher.iter(|| reference_df48046eb2186ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09FADFD7E01E835D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09fadfd7e01e835d(regime);
                    bencher.iter(|| rust_09fadfd7e01e835d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09FADFD7E01E835D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09fadfd7e01e835d(regime);
                    bencher.iter(|| reference_09fadfd7e01e835d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB684E519A6392D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab684e519a6392d3(regime);
                    bencher.iter(|| rust_ab684e519a6392d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB684E519A6392D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab684e519a6392d3(regime);
                    bencher.iter(|| reference_ab684e519a6392d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE09D76F0F4EF2D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe09d76f0f4ef2d8(regime);
                    bencher.iter(|| rust_fe09d76f0f4ef2d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE09D76F0F4EF2D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe09d76f0f4ef2d8(regime);
                    bencher.iter(|| reference_fe09d76f0f4ef2d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D373A9CB5AA5A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d373a9cb5aa5a9d(regime);
                    bencher.iter(|| rust_9d373a9cb5aa5a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D373A9CB5AA5A9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d373a9cb5aa5a9d(regime);
                    bencher.iter(|| reference_9d373a9cb5aa5a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AE42EE3CFA532E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ae42ee3cfa532e8(regime);
                    bencher.iter(|| rust_1ae42ee3cfa532e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AE42EE3CFA532E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ae42ee3cfa532e8(regime);
                    bencher.iter(|| reference_1ae42ee3cfa532e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFF6241248C52ABD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bff6241248c52abd(regime);
                    bencher.iter(|| rust_bff6241248c52abd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFF6241248C52ABD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bff6241248c52abd(regime);
                    bencher.iter(|| reference_bff6241248c52abd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5639CC472D8FCA6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5639cc472d8fca6b(regime);
                    bencher.iter(|| rust_5639cc472d8fca6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5639CC472D8FCA6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5639cc472d8fca6b(regime);
                    bencher.iter(|| reference_5639cc472d8fca6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A16A82F17DB9E309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a16a82f17db9e309(regime);
                    bencher.iter(|| rust_a16a82f17db9e309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A16A82F17DB9E309.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a16a82f17db9e309(regime);
                    bencher.iter(|| reference_a16a82f17db9e309(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3B0CFDAB3B41AB2E , REFERENCE_3B0CFDAB3B41AB2E , RUST_913907C9CF198778 , REFERENCE_913907C9CF198778 , RUST_246D62E51B4F32A2 , REFERENCE_246D62E51B4F32A2 , RUST_52EE83B5F14C90A2 , REFERENCE_52EE83B5F14C90A2 , RUST_141A21EB27591162 , REFERENCE_141A21EB27591162 , RUST_2AA858C71940344B , REFERENCE_2AA858C71940344B , RUST_423A43A3E6F32AC5 , REFERENCE_423A43A3E6F32AC5 , RUST_47327F5BD7B8C5B5 , REFERENCE_47327F5BD7B8C5B5 , RUST_B65156E2DC7D176C , REFERENCE_B65156E2DC7D176C , RUST_EBB3EA3C36880C97 , REFERENCE_EBB3EA3C36880C97 , RUST_F2FA0A79FC541DA2 , REFERENCE_F2FA0A79FC541DA2 , RUST_BB02D8696276B238 , REFERENCE_BB02D8696276B238 , RUST_8203581B541CFDE4 , REFERENCE_8203581B541CFDE4 , RUST_0964F75C9D55BF25 , REFERENCE_0964F75C9D55BF25 , RUST_35FB408B2C3D2BD8 , REFERENCE_35FB408B2C3D2BD8 , RUST_BC75002D85A17231 , REFERENCE_BC75002D85A17231 , RUST_4A565B6A8F8D1BCC , REFERENCE_4A565B6A8F8D1BCC , RUST_AE85022D8F70D53F , REFERENCE_AE85022D8F70D53F , RUST_B14849B787624410 , REFERENCE_B14849B787624410 , RUST_6547D832D7CF3D6D , REFERENCE_6547D832D7CF3D6D , RUST_9044E7B958E8D987 , REFERENCE_9044E7B958E8D987 , RUST_92F829DAF929B903 , REFERENCE_92F829DAF929B903 , RUST_A62B0B46383AD851 , REFERENCE_A62B0B46383AD851 , RUST_DF48046EB2186EC8 , REFERENCE_DF48046EB2186EC8 , RUST_09FADFD7E01E835D , REFERENCE_09FADFD7E01E835D , RUST_AB684E519A6392D3 , REFERENCE_AB684E519A6392D3 , RUST_FE09D76F0F4EF2D8 , REFERENCE_FE09D76F0F4EF2D8 , RUST_9D373A9CB5AA5A9D , REFERENCE_9D373A9CB5AA5A9D , RUST_1AE42EE3CFA532E8 , REFERENCE_1AE42EE3CFA532E8 , RUST_BFF6241248C52ABD , REFERENCE_BFF6241248C52ABD , RUST_5639CC472D8FCA6B , REFERENCE_5639CC472D8FCA6B , RUST_A16A82F17DB9E309 , REFERENCE_A16A82F17DB9E309] , } , } ,);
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
