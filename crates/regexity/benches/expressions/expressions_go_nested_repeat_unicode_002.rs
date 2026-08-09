//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_002";
regexity::regex!(Native0, "jinzhu/gorm(@.*)?/.*test.go", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "jinzhu/gorm(@.*)?/.*test.go", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "incoming\\+(?:[A-Za-z0-9._-]+-)?\\d+-([A-Za-z0-9_-]+)-(?:issue(?:-\\d+)?|merge-request)@",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "incoming\\+(?:[A-Za-z0-9._-]+-)?\\d+-([A-Za-z0-9_-]+)-(?:issue(?:-\\d+)?|merge-request)@",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?s)```(?:[\\w]*\\n)?[\\s\\S]*?```", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?s)```(?:[\\w]*\\n)?[\\s\\S]*?```", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "-[v]?\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "-[v]?\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "https?:\\/\\/(.*)\\.s3(-([^.]+))?\\.amazonaws\\.com\\/?",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "https?:\\/\\/(.*)\\.s3(-([^.]+))?\\.amazonaws\\.com\\/?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "https?://drive\\.uc\\.cn/s/[0-9a-zA-Z]+(\\?[^\"'\\s]*)?",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "https?://drive\\.uc\\.cn/s/[0-9a-zA-Z]+(\\?[^\"'\\s]*)?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "https?://[^/\\s]+((?:/[^\\s)\\]\"'>]*)?)",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "https?://[^/\\s]+((?:/[^\\s)\\]\"'>]*)?)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "https?://\\S+/([^\\s/]+)/([^\\s/]+)/src/commit/([0-9a-f]{7,64})(/\\S+)#(L\\d+(-L\\d+)?)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "https?://\\S+/([^\\s/]+)/([^\\s/]+)/src/commit/([0-9a-f]{7,64})(/\\S+)#(L\\d+(-L\\d+)?)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "https?://(?:\\S+/){4,5}([0-9a-f]{7,64})(\\.\\.\\.?)([0-9a-f]{7,64})?(#[-+~_%.a-zA-Z0-9]+)?",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "https?://(?:\\S+/){4,5}([0-9a-f]{7,64})(\\.\\.\\.?)([0-9a-f]{7,64})?(#[-+~_%.a-zA-Z0-9]+)?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "https?://(?:\\S+/){4,5}([0-9a-f]{40,64})((\\.\\w+)*)(/[-+~%./\\w]+)?(\\?[-+~%.\\w&=]+)?(#[-+~%.\\w]+)?",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "https?://(?:\\S+/){4,5}([0-9a-f]{40,64})((\\.\\w+)*)(/[-+~%./\\w]+)?(\\?[-+~%.\\w&=]+)?(#[-+~%.\\w]+)?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "https?:\\/\\/s3(-([^.]+))?\\.amazonaws\\.com\\/(.*)?",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "https?:\\/\\/s3(-([^.]+))?\\.amazonaws\\.com\\/(.*)?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "</?(?:function|parameter)(?:\\s+name=\"[^\"]*\")?>",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "</?(?:function|parameter)(?:\\s+name=\"[^\"]*\")?>",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "/v\\d\\w*?(/[a-zA-Z0-9-]*)(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "/v\\d\\w*?(/[a-zA-Z0-9-]*)(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "github\\.com/projectdiscovery/nuclei/v3/(?:internal|pkg)/(?:.*/)?([A-Za-z.]+)",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "github\\.com/projectdiscovery/nuclei/v3/(?:internal|pkg)/(?:.*/)?([A-Za-z.]+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)⛉\\s*(?:\\[[^\\]\\r\\n]+\\]\\s*)?([^·\\r\\n]+)",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?m)⛉\\s*(?:\\[[^\\]\\r\\n]+\\]\\s*)?([^·\\r\\n]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i:(?:application|text)/(?:[^;]+\\+)?xml)",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i:(?:application|text)/(?:[^;]+\\+)?xml)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?i:(?:application|text)/(?:[^;]+\\+)?json)",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?i:(?:application|text)/(?:[^;]+\\+)?json)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(\\s*-\\s*)+", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(\\s*-\\s*)+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(--api-versions [^ ]+ )+", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(--api-versions [^ ]+ )+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?:@([^\\s\"]+))+", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?:@([^\\s\"]+))+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 16347usize,
        id: "82377b57e4431cd0",
        pattern: "jinzhu/gorm(@.*)?/.*test.go",
        engine: "Go regexp (RE2)",
        url: "https://github.com/goldenerr/base-gin/blob/27e917eed9f61aeee041f500be0b8231f6a3c9ba/base/jinzhu/gorm/utils.go#L29",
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
        index: 16430usize,
        id: "d552d429e04dc194",
        pattern: "incoming\\+(?:[A-Za-z0-9._-]+-)?\\d+-([A-Za-z0-9_-]+)-(?:issue(?:-\\d+)?|merge-request)@",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L127",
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
        index: 15817usize,
        id: "496900c8b31ffabf",
        pattern: "(?s)```(?:[\\w]*\\n)?[\\s\\S]*?```",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L44",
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
        index: 15692usize,
        id: "b06634c062ad7081",
        pattern: "-[v]?\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L394",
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
        index: 15715usize,
        id: "44d66081c7617cd7",
        pattern: "https?:\\/\\/(.*)\\.s3(-([^.]+))?\\.amazonaws\\.com\\/?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/components/imguploader/imguploader.go#L164",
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
        index: 15893usize,
        id: "30129de4f7a55579",
        pattern: "https?://drive\\.uc\\.cn/s/[0-9a-zA-Z]+(\\?[^\"'\\s]*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/shandian/shandian.go#L24",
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
        index: 16685usize,
        id: "f5fff9d6b9bb9a55",
        pattern: "https?://[^/\\s]+((?:/[^\\s)\\]\"'>]*)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L61",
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
        index: 13426usize,
        id: "46e1572514aad954",
        pattern: "https?://\\S+/([^\\s/]+)/([^\\s/]+)/src/commit/([0-9a-f]{7,64})(/\\S+)#(L\\d+(-L\\d+)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 13412usize,
        id: "dcbcbbc238c1c290",
        pattern: "https?://(?:\\S+/){4,5}([0-9a-f]{7,64})(\\.\\.\\.?)([0-9a-f]{7,64})?(#[-+~_%.a-zA-Z0-9]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 13411usize,
        id: "20088ba719b50d80",
        pattern: "https?://(?:\\S+/){4,5}([0-9a-f]{40,64})((\\.\\w+)*)(/[-+~%./\\w]+)?(\\?[-+~%.\\w&=]+)?(#[-+~%.\\w]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 15716usize,
        id: "108e039831358487",
        pattern: "https?:\\/\\/s3(-([^.]+))?\\.amazonaws\\.com\\/(.*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/components/imguploader/imguploader.go#L176",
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
        index: 15721usize,
        id: "ea01f802679bfe7d",
        pattern: "</?(?:function|parameter)(?:\\s+name=\"[^\"]*\")?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/model/parsers/qwen3coder.go#L406",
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
        index: 3673usize,
        id: "7a8587b72da23d87",
        pattern: "/v\\d\\w*?(/[a-zA-Z0-9-]*)(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?(/[a-zA-Z0-9-]*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/metrics/kubectl/util.go",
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
        index: 13335usize,
        id: "0ebfe413a00ab7fd",
        pattern: "github\\.com/projectdiscovery/nuclei/v3/(?:internal|pkg)/(?:.*/)?([A-Za-z.]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/cmd/docgen/docgen.go",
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
        index: 16458usize,
        id: "391836cfff6fb026",
        pattern: "(?m)⛉\\s*(?:\\[[^\\]\\r\\n]+\\]\\s*)?([^·\\r\\n]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L273",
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
        index: 1601usize,
        id: "d47e128f11406051",
        pattern: "(?i:(?:application|text)/(?:[^;]+\\+)?xml)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/pkg/client-go/client.go",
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
        index: 1600usize,
        id: "d2d4d334a435b36a",
        pattern: "(?i:(?:application|text)/(?:[^;]+\\+)?json)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/pkg/client-go/client.go",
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
        index: 16224usize,
        id: "a265c32568075008",
        pattern: "(\\s*-\\s*)+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L305",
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
        index: 620usize,
        id: "c4e100b45abdc3e8",
        pattern: "(--api-versions [^ ]+ )+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/helm/cmd.go",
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
        index: 895usize,
        id: "eb5e5b0c49c6642b",
        pattern: "(?:@([^\\s\"]+))+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/readme_config_includer/generator.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_82377b57e4431cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82377B57E4431CD0,
        GROUP_NAME,
        "count_rust_jinzhu_gorm_test_go_82377b57e4431cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82377b57e4431cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82377b57e4431cd0)]
    fn rust_82377b57e4431cd0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82377b57e4431cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82377b57e4431cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82377B57E4431CD0,
        GROUP_NAME,
        "count_rust_jinzhu_gorm_test_go_82377b57e4431cd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82377b57e4431cd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82377b57e4431cd0)]
    fn reference_82377b57e4431cd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82377b57e4431cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d552d429e04dc194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D552D429E04DC194,
        GROUP_NAME,
        "count_rust_incoming_a_za_z0_d552d429e04dc194"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d552d429e04dc194)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d552d429e04dc194)]
    fn rust_d552d429e04dc194(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d552d429e04dc194"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d552d429e04dc194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D552D429E04DC194,
        GROUP_NAME,
        "count_rust_incoming_a_za_z0_d552d429e04dc194"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d552d429e04dc194)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d552d429e04dc194)]
    fn reference_d552d429e04dc194(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d552d429e04dc194"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_496900c8b31ffabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_496900C8B31FFABF,
        GROUP_NAME,
        "count_rust_s_w_n_s_496900c8b31ffabf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_496900c8b31ffabf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_496900c8b31ffabf)]
    fn rust_496900c8b31ffabf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_496900c8b31ffabf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_496900c8b31ffabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_496900C8B31FFABF,
        GROUP_NAME,
        "count_rust_s_w_n_s_496900c8b31ffabf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_496900c8b31ffabf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_496900c8b31ffabf)]
    fn reference_496900c8b31ffabf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_496900c8b31ffabf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b06634c062ad7081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B06634C062AD7081,
        GROUP_NAME,
        "count_go_v_d_d_d_b06634c062ad7081"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b06634c062ad7081)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b06634c062ad7081)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b06634c062ad7081)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b06634c062ad7081)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b06634c062ad7081)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b06634c062ad7081)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b06634c062ad7081)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b06634c062ad7081)]
    #[bench::space_run(args = (8usize), setup = setup_native_b06634c062ad7081)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b06634c062ad7081)]
    #[bench::alternating(args = (10usize), setup = setup_native_b06634c062ad7081)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b06634c062ad7081)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b06634c062ad7081)]
    fn native_b06634c062ad7081(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b06634c062ad7081"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b06634c062ad7081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B06634C062AD7081,
        GROUP_NAME,
        "count_rust_v_d_d_d_b06634c062ad7081"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b06634c062ad7081)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b06634c062ad7081)]
    fn rust_b06634c062ad7081(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b06634c062ad7081"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b06634c062ad7081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B06634C062AD7081,
        GROUP_NAME,
        "count_rust_v_d_d_d_b06634c062ad7081"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b06634c062ad7081)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b06634c062ad7081)]
    fn reference_b06634c062ad7081(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b06634c062ad7081"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44d66081c7617cd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44D66081C7617CD7,
        GROUP_NAME,
        "count_rust_https_s3_amazonaws_com_44d66081c7617cd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44d66081c7617cd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44d66081c7617cd7)]
    fn rust_44d66081c7617cd7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44d66081c7617cd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44d66081c7617cd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44D66081C7617CD7,
        GROUP_NAME,
        "count_rust_https_s3_amazonaws_com_44d66081c7617cd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44d66081c7617cd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44d66081c7617cd7)]
    fn reference_44d66081c7617cd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44d66081c7617cd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30129de4f7a55579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30129DE4F7A55579,
        GROUP_NAME,
        "count_rust_https_drive_uc_cn_30129de4f7a55579"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30129de4f7a55579)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30129de4f7a55579)]
    fn rust_30129de4f7a55579(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30129de4f7a55579"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30129de4f7a55579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30129DE4F7A55579,
        GROUP_NAME,
        "count_rust_https_drive_uc_cn_30129de4f7a55579"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30129de4f7a55579)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30129de4f7a55579)]
    fn reference_30129de4f7a55579(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30129de4f7a55579"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5fff9d6b9bb9a55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5FFF9D6B9BB9A55,
        GROUP_NAME,
        "count_rust_https_s_s_f5fff9d6b9bb9a55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5fff9d6b9bb9a55)]
    fn rust_f5fff9d6b9bb9a55(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5fff9d6b9bb9a55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5fff9d6b9bb9a55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5FFF9D6B9BB9A55,
        GROUP_NAME,
        "count_rust_https_s_s_f5fff9d6b9bb9a55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5fff9d6b9bb9a55)]
    fn reference_f5fff9d6b9bb9a55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5fff9d6b9bb9a55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46e1572514aad954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46E1572514AAD954,
        GROUP_NAME,
        "count_rust_https_s_s_s_46e1572514aad954"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46e1572514aad954)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46e1572514aad954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46e1572514aad954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46e1572514aad954)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46e1572514aad954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46e1572514aad954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46e1572514aad954)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46e1572514aad954)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46e1572514aad954)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46e1572514aad954)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46e1572514aad954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46e1572514aad954)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46e1572514aad954)]
    fn rust_46e1572514aad954(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46e1572514aad954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46e1572514aad954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46E1572514AAD954,
        GROUP_NAME,
        "count_rust_https_s_s_s_46e1572514aad954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46e1572514aad954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46e1572514aad954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46e1572514aad954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46e1572514aad954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46e1572514aad954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46e1572514aad954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46e1572514aad954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46e1572514aad954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46e1572514aad954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46e1572514aad954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46e1572514aad954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46e1572514aad954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46e1572514aad954)]
    fn reference_46e1572514aad954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46e1572514aad954"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcbcbbc238c1c290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCBCBBC238C1C290,
        GROUP_NAME,
        "count_rust_https_s_4_5_dcbcbbc238c1c290"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcbcbbc238c1c290)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcbcbbc238c1c290)]
    fn rust_dcbcbbc238c1c290(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcbcbbc238c1c290"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcbcbbc238c1c290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCBCBBC238C1C290,
        GROUP_NAME,
        "count_rust_https_s_4_5_dcbcbbc238c1c290"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcbcbbc238c1c290)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcbcbbc238c1c290)]
    fn reference_dcbcbbc238c1c290(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcbcbbc238c1c290"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20088ba719b50d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20088BA719B50D80,
        GROUP_NAME,
        "count_rust_https_s_4_5_20088ba719b50d80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20088ba719b50d80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20088ba719b50d80)]
    fn rust_20088ba719b50d80(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20088ba719b50d80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20088ba719b50d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20088BA719B50D80,
        GROUP_NAME,
        "count_rust_https_s_4_5_20088ba719b50d80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20088ba719b50d80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20088ba719b50d80)]
    fn reference_20088ba719b50d80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20088ba719b50d80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_108e039831358487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_108E039831358487,
        GROUP_NAME,
        "count_rust_https_s3_amazonaws_com_108e039831358487"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_108e039831358487)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_108e039831358487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_108e039831358487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_108e039831358487)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_108e039831358487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_108e039831358487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_108e039831358487)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_108e039831358487)]
    #[bench::space_run(args = (8usize), setup = setup_rust_108e039831358487)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_108e039831358487)]
    #[bench::alternating(args = (10usize), setup = setup_rust_108e039831358487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_108e039831358487)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_108e039831358487)]
    fn rust_108e039831358487(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_108e039831358487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_108e039831358487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_108E039831358487,
        GROUP_NAME,
        "count_rust_https_s3_amazonaws_com_108e039831358487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_108e039831358487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_108e039831358487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_108e039831358487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_108e039831358487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_108e039831358487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_108e039831358487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_108e039831358487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_108e039831358487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_108e039831358487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_108e039831358487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_108e039831358487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_108e039831358487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_108e039831358487)]
    fn reference_108e039831358487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_108e039831358487"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea01f802679bfe7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA01F802679BFE7D,
        GROUP_NAME,
        "count_rust_function_parameter_s_name_ea01f802679bfe7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea01f802679bfe7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea01f802679bfe7d)]
    fn rust_ea01f802679bfe7d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea01f802679bfe7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea01f802679bfe7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA01F802679BFE7D,
        GROUP_NAME,
        "count_rust_function_parameter_s_name_ea01f802679bfe7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea01f802679bfe7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea01f802679bfe7d)]
    fn reference_ea01f802679bfe7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea01f802679bfe7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a8587b72da23d87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A8587B72DA23D87,
        GROUP_NAME,
        "count_rust_v_d_w_a_7a8587b72da23d87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a8587b72da23d87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a8587b72da23d87)]
    fn rust_7a8587b72da23d87(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a8587b72da23d87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a8587b72da23d87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A8587B72DA23D87,
        GROUP_NAME,
        "count_rust_v_d_w_a_7a8587b72da23d87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a8587b72da23d87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a8587b72da23d87)]
    fn reference_7a8587b72da23d87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a8587b72da23d87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ebfe413a00ab7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EBFE413A00AB7FD,
        GROUP_NAME,
        "count_rust_github_com_projectdiscovery_0ebfe413a00ab7fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ebfe413a00ab7fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ebfe413a00ab7fd)]
    fn rust_0ebfe413a00ab7fd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ebfe413a00ab7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ebfe413a00ab7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EBFE413A00AB7FD,
        GROUP_NAME,
        "count_rust_github_com_projectdiscovery_0ebfe413a00ab7fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ebfe413a00ab7fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ebfe413a00ab7fd)]
    fn reference_0ebfe413a00ab7fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ebfe413a00ab7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_391836cfff6fb026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_391836CFFF6FB026,
        GROUP_NAME,
        "count_rust_m_s_r_n_391836cfff6fb026"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::space_run(args = (8usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::alternating(args = (10usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_391836cfff6fb026)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_391836cfff6fb026)]
    fn rust_391836cfff6fb026(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_391836cfff6fb026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_391836cfff6fb026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_391836CFFF6FB026,
        GROUP_NAME,
        "count_rust_m_s_r_n_391836cfff6fb026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_391836cfff6fb026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_391836cfff6fb026)]
    fn reference_391836cfff6fb026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_391836cfff6fb026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d47e128f11406051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D47E128F11406051,
        GROUP_NAME,
        "count_rust_i_application_text_xml_d47e128f11406051"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d47e128f11406051)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d47e128f11406051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d47e128f11406051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d47e128f11406051)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d47e128f11406051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d47e128f11406051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d47e128f11406051)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d47e128f11406051)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d47e128f11406051)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d47e128f11406051)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d47e128f11406051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d47e128f11406051)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d47e128f11406051)]
    fn rust_d47e128f11406051(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d47e128f11406051"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d47e128f11406051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D47E128F11406051,
        GROUP_NAME,
        "count_rust_i_application_text_xml_d47e128f11406051"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d47e128f11406051)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d47e128f11406051)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d47e128f11406051)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d47e128f11406051)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d47e128f11406051)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d47e128f11406051)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d47e128f11406051)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d47e128f11406051)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d47e128f11406051)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d47e128f11406051)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d47e128f11406051)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d47e128f11406051)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d47e128f11406051)]
    fn reference_d47e128f11406051(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d47e128f11406051"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2d4d334a435b36a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2D4D334A435B36A,
        GROUP_NAME,
        "count_rust_i_application_text_json_d2d4d334a435b36a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2d4d334a435b36a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2d4d334a435b36a)]
    fn rust_d2d4d334a435b36a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2d4d334a435b36a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2d4d334a435b36a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2D4D334A435B36A,
        GROUP_NAME,
        "count_rust_i_application_text_json_d2d4d334a435b36a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2d4d334a435b36a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2d4d334a435b36a)]
    fn reference_d2d4d334a435b36a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2d4d334a435b36a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a265c32568075008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A265C32568075008, GROUP_NAME, "count_rust_s_s_a265c32568075008")]
    #[bench::empty(args = (0usize), setup = setup_rust_a265c32568075008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a265c32568075008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a265c32568075008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a265c32568075008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a265c32568075008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a265c32568075008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a265c32568075008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a265c32568075008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a265c32568075008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a265c32568075008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a265c32568075008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a265c32568075008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a265c32568075008)]
    fn rust_a265c32568075008(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a265c32568075008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a265c32568075008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A265C32568075008,
        GROUP_NAME,
        "count_rust_s_s_a265c32568075008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a265c32568075008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a265c32568075008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a265c32568075008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a265c32568075008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a265c32568075008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a265c32568075008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a265c32568075008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a265c32568075008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a265c32568075008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a265c32568075008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a265c32568075008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a265c32568075008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a265c32568075008)]
    fn reference_a265c32568075008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a265c32568075008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4e100b45abdc3e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4E100B45ABDC3E8,
        GROUP_NAME,
        "count_rust_api_versions_c4e100b45abdc3e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4e100b45abdc3e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4e100b45abdc3e8)]
    fn rust_c4e100b45abdc3e8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4e100b45abdc3e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4e100b45abdc3e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4E100B45ABDC3E8,
        GROUP_NAME,
        "count_rust_api_versions_c4e100b45abdc3e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4e100b45abdc3e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4e100b45abdc3e8)]
    fn reference_c4e100b45abdc3e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4e100b45abdc3e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb5e5b0c49c6642b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB5E5B0C49C6642B, GROUP_NAME, "count_rust_s_eb5e5b0c49c6642b")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb5e5b0c49c6642b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb5e5b0c49c6642b)]
    fn rust_eb5e5b0c49c6642b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb5e5b0c49c6642b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb5e5b0c49c6642b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB5E5B0C49C6642B,
        GROUP_NAME,
        "count_rust_s_eb5e5b0c49c6642b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb5e5b0c49c6642b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb5e5b0c49c6642b)]
    fn reference_eb5e5b0c49c6642b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb5e5b0c49c6642b"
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
                criterion::BenchmarkId::new(RUST_82377B57E4431CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82377b57e4431cd0(regime);
                    bencher.iter(|| rust_82377b57e4431cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82377B57E4431CD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82377b57e4431cd0(regime);
                    bencher.iter(|| reference_82377b57e4431cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D552D429E04DC194.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d552d429e04dc194(regime);
                    bencher.iter(|| rust_d552d429e04dc194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D552D429E04DC194.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d552d429e04dc194(regime);
                    bencher.iter(|| reference_d552d429e04dc194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_496900C8B31FFABF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_496900c8b31ffabf(regime);
                    bencher.iter(|| rust_496900c8b31ffabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_496900C8B31FFABF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_496900c8b31ffabf(regime);
                    bencher.iter(|| reference_496900c8b31ffabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B06634C062AD7081.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b06634c062ad7081(regime);
                    bencher.iter(|| native_b06634c062ad7081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B06634C062AD7081.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b06634c062ad7081(regime);
                    bencher.iter(|| rust_b06634c062ad7081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B06634C062AD7081.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b06634c062ad7081(regime);
                    bencher.iter(|| reference_b06634c062ad7081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44D66081C7617CD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44d66081c7617cd7(regime);
                    bencher.iter(|| rust_44d66081c7617cd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44D66081C7617CD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44d66081c7617cd7(regime);
                    bencher.iter(|| reference_44d66081c7617cd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30129DE4F7A55579.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30129de4f7a55579(regime);
                    bencher.iter(|| rust_30129de4f7a55579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30129DE4F7A55579.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30129de4f7a55579(regime);
                    bencher.iter(|| reference_30129de4f7a55579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5FFF9D6B9BB9A55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5fff9d6b9bb9a55(regime);
                    bencher.iter(|| rust_f5fff9d6b9bb9a55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5FFF9D6B9BB9A55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5fff9d6b9bb9a55(regime);
                    bencher.iter(|| reference_f5fff9d6b9bb9a55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46E1572514AAD954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46e1572514aad954(regime);
                    bencher.iter(|| rust_46e1572514aad954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46E1572514AAD954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46e1572514aad954(regime);
                    bencher.iter(|| reference_46e1572514aad954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCBCBBC238C1C290.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcbcbbc238c1c290(regime);
                    bencher.iter(|| rust_dcbcbbc238c1c290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCBCBBC238C1C290.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcbcbbc238c1c290(regime);
                    bencher.iter(|| reference_dcbcbbc238c1c290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20088BA719B50D80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20088ba719b50d80(regime);
                    bencher.iter(|| rust_20088ba719b50d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20088BA719B50D80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20088ba719b50d80(regime);
                    bencher.iter(|| reference_20088ba719b50d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_108E039831358487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_108e039831358487(regime);
                    bencher.iter(|| rust_108e039831358487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_108E039831358487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_108e039831358487(regime);
                    bencher.iter(|| reference_108e039831358487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA01F802679BFE7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea01f802679bfe7d(regime);
                    bencher.iter(|| rust_ea01f802679bfe7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA01F802679BFE7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea01f802679bfe7d(regime);
                    bencher.iter(|| reference_ea01f802679bfe7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A8587B72DA23D87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a8587b72da23d87(regime);
                    bencher.iter(|| rust_7a8587b72da23d87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A8587B72DA23D87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a8587b72da23d87(regime);
                    bencher.iter(|| reference_7a8587b72da23d87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EBFE413A00AB7FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ebfe413a00ab7fd(regime);
                    bencher.iter(|| rust_0ebfe413a00ab7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EBFE413A00AB7FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ebfe413a00ab7fd(regime);
                    bencher.iter(|| reference_0ebfe413a00ab7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_391836CFFF6FB026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_391836cfff6fb026(regime);
                    bencher.iter(|| rust_391836cfff6fb026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_391836CFFF6FB026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_391836cfff6fb026(regime);
                    bencher.iter(|| reference_391836cfff6fb026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D47E128F11406051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d47e128f11406051(regime);
                    bencher.iter(|| rust_d47e128f11406051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D47E128F11406051.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d47e128f11406051(regime);
                    bencher.iter(|| reference_d47e128f11406051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2D4D334A435B36A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2d4d334a435b36a(regime);
                    bencher.iter(|| rust_d2d4d334a435b36a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2D4D334A435B36A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2d4d334a435b36a(regime);
                    bencher.iter(|| reference_d2d4d334a435b36a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A265C32568075008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a265c32568075008(regime);
                    bencher.iter(|| rust_a265c32568075008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A265C32568075008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a265c32568075008(regime);
                    bencher.iter(|| reference_a265c32568075008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4E100B45ABDC3E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4e100b45abdc3e8(regime);
                    bencher.iter(|| rust_c4e100b45abdc3e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4E100B45ABDC3E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4e100b45abdc3e8(regime);
                    bencher.iter(|| reference_c4e100b45abdc3e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB5E5B0C49C6642B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb5e5b0c49c6642b(regime);
                    bencher.iter(|| rust_eb5e5b0c49c6642b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB5E5B0C49C6642B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb5e5b0c49c6642b(regime);
                    bencher.iter(|| reference_eb5e5b0c49c6642b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_82377B57E4431CD0 , REFERENCE_82377B57E4431CD0 , RUST_D552D429E04DC194 , REFERENCE_D552D429E04DC194 , RUST_496900C8B31FFABF , REFERENCE_496900C8B31FFABF , NATIVE_B06634C062AD7081 , RUST_B06634C062AD7081 , REFERENCE_B06634C062AD7081 , RUST_44D66081C7617CD7 , REFERENCE_44D66081C7617CD7 , RUST_30129DE4F7A55579 , REFERENCE_30129DE4F7A55579 , RUST_F5FFF9D6B9BB9A55 , REFERENCE_F5FFF9D6B9BB9A55 , RUST_46E1572514AAD954 , REFERENCE_46E1572514AAD954 , RUST_DCBCBBC238C1C290 , REFERENCE_DCBCBBC238C1C290 , RUST_20088BA719B50D80 , REFERENCE_20088BA719B50D80 , RUST_108E039831358487 , REFERENCE_108E039831358487 , RUST_EA01F802679BFE7D , REFERENCE_EA01F802679BFE7D , RUST_7A8587B72DA23D87 , REFERENCE_7A8587B72DA23D87 , RUST_0EBFE413A00AB7FD , REFERENCE_0EBFE413A00AB7FD , RUST_391836CFFF6FB026 , REFERENCE_391836CFFF6FB026 , RUST_D47E128F11406051 , REFERENCE_D47E128F11406051 , RUST_D2D4D334A435B36A , REFERENCE_D2D4D334A435B36A , RUST_A265C32568075008 , REFERENCE_A265C32568075008 , RUST_C4E100B45ABDC3E8 , REFERENCE_C4E100B45ABDC3E8 , RUST_EB5E5B0C49C6642B , REFERENCE_EB5E5B0C49C6642B] , } , } ,);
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
