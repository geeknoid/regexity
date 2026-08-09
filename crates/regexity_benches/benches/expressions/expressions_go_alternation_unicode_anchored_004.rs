//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_anchored_004";
regexity::regex!(
    Native0,
    "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+)/([0-9a-zA-Z-_\\.]+)@([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+)/([0-9a-zA-Z-_\\.]+)@([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:\\s|^|\\(|\\[)([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[.,:](\\s|$))",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:\\s|^|\\(|\\[)([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[.,:](\\s|$))",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?:\\s|^|\\(|\\[|\\'|\\\")([#!][0-9]+)(?:\\s|$|\\)|\\]|\\'|\\\"|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?:\\s|^|\\(|\\[|\\'|\\\")([#!][0-9]+)(?:\\s|$|\\)|\\]|\\'|\\\"|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:\\s|^|\\(|\\[|\\\"|\\')([A-Z]{1,10}-[1-9][0-9]*)(?:\\s|$|\\)|\\]|:|\\.(\\s|$)|\\\"|\\'|,)",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:\\s|^|\\(|\\[|\\\"|\\')([A-Z]{1,10}-[1-9][0-9]*)(?:\\s|$|\\)|\\]|:|\\.(\\s|$)|\\\"|\\'|,)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(^\\s*[-*]\\s\\[[xX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[xX]\\]\\s.)",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(^\\s*[-*]\\s\\[[xX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[xX]\\]\\s.)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(^\\s*[-*]\\s\\[[\\sxX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[\\sxX]\\]\\s.)",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(^\\s*[-*]\\s\\[[\\sxX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[\\sxX]\\]\\s.)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?m)(\\/\\*[\\s\\S]*?\\*\\/)|(--.+$)",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?m)(\\/\\*[\\s\\S]*?\\*\\/)|(--.+$)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)(^|[^A-Za-z])liza($|[^A-Za-z0-9])|liza-mas/liza",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?i)(^|[^A-Za-z])liza($|[^A-Za-z0-9])|liza-mas/liza",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?P<analogValue>-?[0-9.]+)\\s(?P<analogUnit>.*)|(?P<status>.+)|^$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?P<analogValue>-?[0-9.]+)\\s(?P<analogUnit>.*)|(?P<status>.+)|^$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(?i)false|true|on$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(?i)false|true|on$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?i)^class$|transition", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?i)^class$|transition", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^sqlite://file:.+\\?.*&?mode=memory($|&.*)|sqlite://(file:)?:memory:\\?.*$|^(:memory:|memory)$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^sqlite://file:.+\\?.*&?mode=memory($|&.*)|sqlite://(file:)?:memory:\\?.*$|^(:memory:|memory)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)\\brate[_ -]?limit\\b|\\b429\\b|too many requests",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)\\brate[_ -]?limit\\b|\\b429\\b|too many requests",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?is)(?:\\btrue\\b|\\bfalse\\b)[\\s)]*(?:=|!=|<>)|(?:=|!=|<>)[\\s(]*(?:\\btrue\\b|\\bfalse\\b)",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?is)(?:\\btrue\\b|\\bfalse\\b)[\\s)]*(?:=|!=|<>)|(?:=|!=|<>)[\\s(]*(?:\\btrue\\b|\\bfalse\\b)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)(?:\\b(?:analysis|commentary|final|assistant|user)\\s+to\\s*=\\s*(?:functions\\.[a-z0-9_-]+|[a-z_]+)|\\bto\\s*=\\s*(?:functions\\.[a-z0-9_-]+|analysis|commentary|final)\\b|\\bfunctions\\.[a-z0-9_-]+\\b|/home/runner/work/|\\.agents/skills/|\\bforce_parallel\\s*:|\\bcode\\s+omitted\\b|\\bomitted\\s+reasoning\\b|全民彩票|娱乐平台开户|娱乐平台|皇平台|彩票平台|一本道|毛片|高清视频免费|不卡免费播放)",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)(?:\\b(?:analysis|commentary|final|assistant|user)\\s+to\\s*=\\s*(?:functions\\.[a-z0-9_-]+|[a-z_]+)|\\bto\\s*=\\s*(?:functions\\.[a-z0-9_-]+|analysis|commentary|final)\\b|\\bfunctions\\.[a-z0-9_-]+\\b|/home/runner/work/|\\.agents/skills/|\\bforce_parallel\\s*:|\\bcode\\s+omitted\\b|\\bomitted\\s+reasoning\\b|全民彩票|娱乐平台开户|娱乐平台|皇平台|彩票平台|一本道|毛片|高清视频免费|不卡免费播放)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)hugo|staticcheck\\.conf|^testenv\\.go$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)hugo|staticcheck\\.conf|^testenv\\.go$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\[[^%]+%([^]]*)][^%]*$|\\[[^%]+%([^]]*)][^%]*%(.*)$|\\[[^%]]+][^%]*%(.*)$|[^%]]*%(.*)$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\[[^%]+%([^]]*)][^%]*$|\\[[^%]+%([^]]*)][^%]*%(.*)$|\\[[^%]]+][^%]*%(.*)$|[^%]]*%(.*)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<p[^>]?>|<div[^>]?>$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<p[^>]?>|<div[^>]?>$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "golang\\.org/x/|github\\.com/syncthing|^[^.]+(/|$)",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "golang\\.org/x/|github\\.com/syncthing|^[^.]+(/|$)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 1018usize,
        id: "a2cf218666a26670",
        pattern: "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+)/([0-9a-zA-Z-_\\.]+)@([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
        index: 1017usize,
        id: "cef95c28538a9834",
        pattern: "(?:\\s|^|\\(|\\[)([0-9a-f]{7,64})(?:\\s|$|\\)|\\]|[.,:](\\s|$))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 1021usize,
        id: "29ed5f6d18724209",
        pattern: "(?:\\s|^|\\(|\\[|\\'|\\\")([#!][0-9]+)(?:\\s|$|\\)|\\]|\\'|\\\"|[:;,.?!]\\s|[:;,.?!]$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
        index: 1020usize,
        id: "46ab9497f8261503",
        pattern: "(?:\\s|^|\\(|\\[|\\\"|\\')([A-Z]{1,10}-[1-9][0-9]*)(?:\\s|$|\\)|\\]|:|\\.(\\s|$)|\\\"|\\'|,)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
        index: 2913usize,
        id: "fa08f7428aae0c83",
        pattern: "(^\\s*[-*]\\s\\[[xX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[xX]\\]\\s.)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/issues/issue.go",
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
        index: 2912usize,
        id: "8087cd5f3a2137dd",
        pattern: "(^\\s*[-*]\\s\\[[\\sxX]\\]\\s.)|(\\n\\s*[-*]\\s\\[[\\sxX]\\]\\s.)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/issues/issue.go",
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
        index: 1646usize,
        id: "f380860e5997a522",
        pattern: "(?m)(\\/\\*[\\s\\S]*?\\*\\/)|(--.+$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/view.go",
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
        index: 16064usize,
        id: "4687097e646292b1",
        pattern: "(?i)(^|[^A-Za-z])liza($|[^A-Za-z0-9])|liza-mas/liza",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liza-mas/liza/blob/a22c12381c5d884d2586a48aaaa517bca184f9cf/cmd/liza/brand_smoke_test.go#L128",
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
        index: 9471usize,
        id: "85d92b32cb05aa65",
        pattern: "^(?P<analogValue>-?[0-9.]+)\\s(?P<analogUnit>.*)|(?P<status>.+)|^$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ipmi_sensor/ipmi_sensor.go",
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
        index: 9512usize,
        id: "995a37ce1d9f7bc4",
        pattern: "^(?i)false|true|on$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/x/map_json.go",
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
        index: 1581usize,
        id: "9b397c799e57c44b",
        pattern: "(?i)^class$|transition",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/publisher/htmlElementsCollector.go",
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
        index: 12854usize,
        id: "00bd71aca62f2635",
        pattern: "^sqlite://file:.+\\?.*&?mode=memory($|&.*)|sqlite://(file:)?:memory:\\?.*$|^(:memory:|memory)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/dbal/dsn.go",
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
        index: 16378usize,
        id: "70423e5c9ec71c8c",
        pattern: "(?i)\\brate[_ -]?limit\\b|\\b429\\b|too many requests",
        engine: "Go regexp (RE2)",
        url: "https://github.com/haj/loopback-llm-gateway/blob/706884fb2e5bde2b15426782f76f455bdcd77b18/tests/e2e/clis/clis_test.go#L240",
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
        index: 16096usize,
        id: "e3de0b2bad6c4270",
        pattern: "(?is)(?:\\btrue\\b|\\bfalse\\b)[\\s)]*(?:=|!=|<>)|(?:=|!=|<>)[\\s(]*(?:\\btrue\\b|\\bfalse\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/PostHog/duckgres/blob/388bebd811f9ef95305c5e3d24470b44a0a687de/transpiler/boolpredicates.go#L16",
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
        index: 15623usize,
        id: "e5f4e9cbb1af0f8c",
        pattern: "(?i)(?:\\b(?:analysis|commentary|final|assistant|user)\\s+to\\s*=\\s*(?:functions\\.[a-z0-9_-]+|[a-z_]+)|\\bto\\s*=\\s*(?:functions\\.[a-z0-9_-]+|analysis|commentary|final)\\b|\\bfunctions\\.[a-z0-9_-]+\\b|/home/runner/work/|\\.agents/skills/|\\bforce_parallel\\s*:|\\bcode\\s+omitted\\b|\\bomitted\\s+reasoning\\b|全民彩票|娱乐平台开户|娱乐平台|皇平台|彩票平台|一本道|毛片|高清视频免费|不卡免费播放)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/util.go#L24",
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
        index: 1592usize,
        id: "54dd93a281ba9ad2",
        pattern: "(?i)hugo|staticcheck\\.conf|^testenv\\.go$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/scripts/fork_go_templates/main.go",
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
        index: 7403usize,
        id: "fdeb3bacd2926121",
        pattern: "\\[[^%]+%([^]]*)][^%]*$|\\[[^%]+%([^]]*)][^%]*%(.*)$|\\[[^%]]+][^%]*%(.*)$|[^%]]*%(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/common/socket/socket.go",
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
        index: 4439usize,
        id: "6f618bbaaafdae96",
        pattern: "<p[^>]?>|<div[^>]?>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 13340usize,
        id: "9e767f3159a168c2",
        pattern: "golang\\.org/x/|github\\.com/syncthing|^[^.]+(/|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/copyrights.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_a2cf218666a26670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2CF218666A26670,
        GROUP_NAME,
        "count_rust_s_0_9a_za_a2cf218666a26670"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2cf218666a26670)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2cf218666a26670)]
    fn rust_a2cf218666a26670(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2cf218666a26670"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2cf218666a26670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2CF218666A26670,
        GROUP_NAME,
        "count_rust_s_0_9a_za_a2cf218666a26670"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2cf218666a26670)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2cf218666a26670)]
    fn reference_a2cf218666a26670(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2cf218666a26670"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cef95c28538a9834(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEF95C28538A9834,
        GROUP_NAME,
        "count_rust_s_0_9a_f_cef95c28538a9834"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cef95c28538a9834)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cef95c28538a9834)]
    fn rust_cef95c28538a9834(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cef95c28538a9834"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cef95c28538a9834(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEF95C28538A9834,
        GROUP_NAME,
        "count_rust_s_0_9a_f_cef95c28538a9834"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cef95c28538a9834)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cef95c28538a9834)]
    fn reference_cef95c28538a9834(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cef95c28538a9834"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29ed5f6d18724209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29ED5F6D18724209,
        GROUP_NAME,
        "count_rust_s_0_9_s_29ed5f6d18724209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29ed5f6d18724209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29ed5f6d18724209)]
    fn rust_29ed5f6d18724209(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29ed5f6d18724209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29ed5f6d18724209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29ED5F6D18724209,
        GROUP_NAME,
        "count_rust_s_0_9_s_29ed5f6d18724209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29ed5f6d18724209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29ed5f6d18724209)]
    fn reference_29ed5f6d18724209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29ed5f6d18724209"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46ab9497f8261503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46AB9497F8261503,
        GROUP_NAME,
        "count_rust_s_a_z_1_46ab9497f8261503"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46ab9497f8261503)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46ab9497f8261503)]
    fn rust_46ab9497f8261503(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46ab9497f8261503"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46ab9497f8261503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46AB9497F8261503,
        GROUP_NAME,
        "count_rust_s_a_z_1_46ab9497f8261503"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46ab9497f8261503)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46ab9497f8261503)]
    fn reference_46ab9497f8261503(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46ab9497f8261503"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa08f7428aae0c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA08F7428AAE0C83,
        GROUP_NAME,
        "count_go_s_s_xx_s_fa08f7428aae0c83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa08f7428aae0c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa08f7428aae0c83)]
    fn native_fa08f7428aae0c83(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa08f7428aae0c83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa08f7428aae0c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA08F7428AAE0C83,
        GROUP_NAME,
        "count_rust_s_s_xx_s_fa08f7428aae0c83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa08f7428aae0c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa08f7428aae0c83)]
    fn rust_fa08f7428aae0c83(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa08f7428aae0c83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa08f7428aae0c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA08F7428AAE0C83,
        GROUP_NAME,
        "count_rust_s_s_xx_s_fa08f7428aae0c83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa08f7428aae0c83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa08f7428aae0c83)]
    fn reference_fa08f7428aae0c83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa08f7428aae0c83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8087cd5f3a2137dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8087CD5F3A2137DD,
        GROUP_NAME,
        "count_go_s_s_sxx_s_8087cd5f3a2137dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8087cd5f3a2137dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8087cd5f3a2137dd)]
    fn native_8087cd5f3a2137dd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8087cd5f3a2137dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8087cd5f3a2137dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8087CD5F3A2137DD,
        GROUP_NAME,
        "count_rust_s_s_sxx_s_8087cd5f3a2137dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8087cd5f3a2137dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8087cd5f3a2137dd)]
    fn rust_8087cd5f3a2137dd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8087cd5f3a2137dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8087cd5f3a2137dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8087CD5F3A2137DD,
        GROUP_NAME,
        "count_rust_s_s_sxx_s_8087cd5f3a2137dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8087cd5f3a2137dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8087cd5f3a2137dd)]
    fn reference_8087cd5f3a2137dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8087cd5f3a2137dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f380860e5997a522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F380860E5997A522, GROUP_NAME, "count_rust_m_s_s_f380860e5997a522")]
    #[bench::empty(args = (0usize), setup = setup_rust_f380860e5997a522)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f380860e5997a522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f380860e5997a522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f380860e5997a522)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f380860e5997a522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f380860e5997a522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f380860e5997a522)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f380860e5997a522)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f380860e5997a522)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f380860e5997a522)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f380860e5997a522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f380860e5997a522)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f380860e5997a522)]
    fn rust_f380860e5997a522(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f380860e5997a522"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f380860e5997a522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F380860E5997A522,
        GROUP_NAME,
        "count_rust_m_s_s_f380860e5997a522"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f380860e5997a522)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f380860e5997a522)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f380860e5997a522)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f380860e5997a522)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f380860e5997a522)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f380860e5997a522)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f380860e5997a522)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f380860e5997a522)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f380860e5997a522)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f380860e5997a522)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f380860e5997a522)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f380860e5997a522)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f380860e5997a522)]
    fn reference_f380860e5997a522(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f380860e5997a522"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4687097e646292b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4687097E646292B1,
        GROUP_NAME,
        "count_rust_i_a_za_z_4687097e646292b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4687097e646292b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4687097e646292b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4687097e646292b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4687097e646292b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4687097e646292b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4687097e646292b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4687097e646292b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4687097e646292b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4687097e646292b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4687097e646292b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4687097e646292b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4687097e646292b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4687097e646292b1)]
    fn rust_4687097e646292b1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4687097e646292b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4687097e646292b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4687097E646292B1,
        GROUP_NAME,
        "count_rust_i_a_za_z_4687097e646292b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4687097e646292b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4687097e646292b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4687097e646292b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4687097e646292b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4687097e646292b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4687097e646292b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4687097e646292b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4687097e646292b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4687097e646292b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4687097e646292b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4687097e646292b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4687097e646292b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4687097e646292b1)]
    fn reference_4687097e646292b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4687097e646292b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85d92b32cb05aa65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85D92B32CB05AA65,
        GROUP_NAME,
        "count_rust_p_analogvalue_0_9_85d92b32cb05aa65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85d92b32cb05aa65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85d92b32cb05aa65)]
    fn rust_85d92b32cb05aa65(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85d92b32cb05aa65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85d92b32cb05aa65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85D92B32CB05AA65,
        GROUP_NAME,
        "count_rust_p_analogvalue_0_9_85d92b32cb05aa65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85d92b32cb05aa65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85d92b32cb05aa65)]
    fn reference_85d92b32cb05aa65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85d92b32cb05aa65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_995a37ce1d9f7bc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_995A37CE1D9F7BC4,
        GROUP_NAME,
        "count_rust_i_false_true_on_995a37ce1d9f7bc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_995a37ce1d9f7bc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_995a37ce1d9f7bc4)]
    fn rust_995a37ce1d9f7bc4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_995a37ce1d9f7bc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_995a37ce1d9f7bc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_995A37CE1D9F7BC4,
        GROUP_NAME,
        "count_rust_i_false_true_on_995a37ce1d9f7bc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_995a37ce1d9f7bc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_995a37ce1d9f7bc4)]
    fn reference_995a37ce1d9f7bc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_995a37ce1d9f7bc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b397c799e57c44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B397C799E57C44B,
        GROUP_NAME,
        "count_rust_i_class_transition_9b397c799e57c44b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b397c799e57c44b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b397c799e57c44b)]
    fn rust_9b397c799e57c44b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b397c799e57c44b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b397c799e57c44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B397C799E57C44B,
        GROUP_NAME,
        "count_rust_i_class_transition_9b397c799e57c44b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b397c799e57c44b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b397c799e57c44b)]
    fn reference_9b397c799e57c44b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b397c799e57c44b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00bd71aca62f2635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00BD71ACA62F2635,
        GROUP_NAME,
        "count_rust_sqlite_file_mode_memory_00bd71aca62f2635"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00bd71aca62f2635)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00bd71aca62f2635)]
    fn rust_00bd71aca62f2635(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00bd71aca62f2635"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00bd71aca62f2635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00BD71ACA62F2635,
        GROUP_NAME,
        "count_rust_sqlite_file_mode_memory_00bd71aca62f2635"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00bd71aca62f2635)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00bd71aca62f2635)]
    fn reference_00bd71aca62f2635(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00bd71aca62f2635"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70423e5c9ec71c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70423E5C9EC71C8C,
        GROUP_NAME,
        "count_rust_i_brate_limit_b_70423e5c9ec71c8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70423e5c9ec71c8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70423e5c9ec71c8c)]
    fn rust_70423e5c9ec71c8c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70423e5c9ec71c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70423e5c9ec71c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70423E5C9EC71C8C,
        GROUP_NAME,
        "count_rust_i_brate_limit_b_70423e5c9ec71c8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70423e5c9ec71c8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70423e5c9ec71c8c)]
    fn reference_70423e5c9ec71c8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70423e5c9ec71c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3de0b2bad6c4270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3DE0B2BAD6C4270,
        GROUP_NAME,
        "count_rust_is_btrue_b_bfalse_e3de0b2bad6c4270"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3de0b2bad6c4270)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3de0b2bad6c4270)]
    fn rust_e3de0b2bad6c4270(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3de0b2bad6c4270"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3de0b2bad6c4270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3DE0B2BAD6C4270,
        GROUP_NAME,
        "count_rust_is_btrue_b_bfalse_e3de0b2bad6c4270"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3de0b2bad6c4270)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3de0b2bad6c4270)]
    fn reference_e3de0b2bad6c4270(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3de0b2bad6c4270"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5f4e9cbb1af0f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5F4E9CBB1AF0F8C,
        GROUP_NAME,
        "count_rust_i_b_analysis_commentary_e5f4e9cbb1af0f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5f4e9cbb1af0f8c)]
    fn rust_e5f4e9cbb1af0f8c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5f4e9cbb1af0f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5f4e9cbb1af0f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5F4E9CBB1AF0F8C,
        GROUP_NAME,
        "count_rust_i_b_analysis_commentary_e5f4e9cbb1af0f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5f4e9cbb1af0f8c)]
    fn reference_e5f4e9cbb1af0f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5f4e9cbb1af0f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54dd93a281ba9ad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54DD93A281BA9AD2,
        GROUP_NAME,
        "count_rust_i_hugo_staticcheck_conf_54dd93a281ba9ad2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54dd93a281ba9ad2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54dd93a281ba9ad2)]
    fn rust_54dd93a281ba9ad2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54dd93a281ba9ad2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54dd93a281ba9ad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54DD93A281BA9AD2,
        GROUP_NAME,
        "count_rust_i_hugo_staticcheck_conf_54dd93a281ba9ad2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54dd93a281ba9ad2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54dd93a281ba9ad2)]
    fn reference_54dd93a281ba9ad2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54dd93a281ba9ad2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdeb3bacd2926121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDEB3BACD2926121,
        GROUP_NAME,
        "count_rust_pattern_fdeb3bacd2926121"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdeb3bacd2926121)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdeb3bacd2926121)]
    fn rust_fdeb3bacd2926121(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdeb3bacd2926121"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdeb3bacd2926121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDEB3BACD2926121,
        GROUP_NAME,
        "count_rust_pattern_fdeb3bacd2926121"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdeb3bacd2926121)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdeb3bacd2926121)]
    fn reference_fdeb3bacd2926121(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdeb3bacd2926121"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f618bbaaafdae96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F618BBAAAFDAE96, GROUP_NAME, "count_rust_p_div_6f618bbaaafdae96")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f618bbaaafdae96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f618bbaaafdae96)]
    fn rust_6f618bbaaafdae96(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f618bbaaafdae96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f618bbaaafdae96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F618BBAAAFDAE96,
        GROUP_NAME,
        "count_rust_p_div_6f618bbaaafdae96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f618bbaaafdae96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f618bbaaafdae96)]
    fn reference_6f618bbaaafdae96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f618bbaaafdae96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e767f3159a168c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E767F3159A168C2,
        GROUP_NAME,
        "count_rust_golang_org_x_github_9e767f3159a168c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e767f3159a168c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e767f3159a168c2)]
    fn rust_9e767f3159a168c2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e767f3159a168c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e767f3159a168c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E767F3159A168C2,
        GROUP_NAME,
        "count_rust_golang_org_x_github_9e767f3159a168c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e767f3159a168c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e767f3159a168c2)]
    fn reference_9e767f3159a168c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e767f3159a168c2"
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
                criterion::BenchmarkId::new(RUST_A2CF218666A26670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2cf218666a26670(regime);
                    bencher.iter(|| rust_a2cf218666a26670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2CF218666A26670.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2cf218666a26670(regime);
                    bencher.iter(|| reference_a2cf218666a26670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEF95C28538A9834.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cef95c28538a9834(regime);
                    bencher.iter(|| rust_cef95c28538a9834(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEF95C28538A9834.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cef95c28538a9834(regime);
                    bencher.iter(|| reference_cef95c28538a9834(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29ED5F6D18724209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29ed5f6d18724209(regime);
                    bencher.iter(|| rust_29ed5f6d18724209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29ED5F6D18724209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29ed5f6d18724209(regime);
                    bencher.iter(|| reference_29ed5f6d18724209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46AB9497F8261503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46ab9497f8261503(regime);
                    bencher.iter(|| rust_46ab9497f8261503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46AB9497F8261503.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46ab9497f8261503(regime);
                    bencher.iter(|| reference_46ab9497f8261503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA08F7428AAE0C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa08f7428aae0c83(regime);
                    bencher.iter(|| native_fa08f7428aae0c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA08F7428AAE0C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa08f7428aae0c83(regime);
                    bencher.iter(|| rust_fa08f7428aae0c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA08F7428AAE0C83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa08f7428aae0c83(regime);
                    bencher.iter(|| reference_fa08f7428aae0c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8087CD5F3A2137DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8087cd5f3a2137dd(regime);
                    bencher.iter(|| native_8087cd5f3a2137dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8087CD5F3A2137DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8087cd5f3a2137dd(regime);
                    bencher.iter(|| rust_8087cd5f3a2137dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8087CD5F3A2137DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8087cd5f3a2137dd(regime);
                    bencher.iter(|| reference_8087cd5f3a2137dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F380860E5997A522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f380860e5997a522(regime);
                    bencher.iter(|| rust_f380860e5997a522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F380860E5997A522.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f380860e5997a522(regime);
                    bencher.iter(|| reference_f380860e5997a522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4687097E646292B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4687097e646292b1(regime);
                    bencher.iter(|| rust_4687097e646292b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4687097E646292B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4687097e646292b1(regime);
                    bencher.iter(|| reference_4687097e646292b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85D92B32CB05AA65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85d92b32cb05aa65(regime);
                    bencher.iter(|| rust_85d92b32cb05aa65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85D92B32CB05AA65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85d92b32cb05aa65(regime);
                    bencher.iter(|| reference_85d92b32cb05aa65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_995A37CE1D9F7BC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_995a37ce1d9f7bc4(regime);
                    bencher.iter(|| rust_995a37ce1d9f7bc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_995A37CE1D9F7BC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_995a37ce1d9f7bc4(regime);
                    bencher.iter(|| reference_995a37ce1d9f7bc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B397C799E57C44B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b397c799e57c44b(regime);
                    bencher.iter(|| rust_9b397c799e57c44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B397C799E57C44B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b397c799e57c44b(regime);
                    bencher.iter(|| reference_9b397c799e57c44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00BD71ACA62F2635.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00bd71aca62f2635(regime);
                    bencher.iter(|| rust_00bd71aca62f2635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00BD71ACA62F2635.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00bd71aca62f2635(regime);
                    bencher.iter(|| reference_00bd71aca62f2635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70423E5C9EC71C8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70423e5c9ec71c8c(regime);
                    bencher.iter(|| rust_70423e5c9ec71c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70423E5C9EC71C8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70423e5c9ec71c8c(regime);
                    bencher.iter(|| reference_70423e5c9ec71c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3DE0B2BAD6C4270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3de0b2bad6c4270(regime);
                    bencher.iter(|| rust_e3de0b2bad6c4270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3DE0B2BAD6C4270.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3de0b2bad6c4270(regime);
                    bencher.iter(|| reference_e3de0b2bad6c4270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5F4E9CBB1AF0F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5f4e9cbb1af0f8c(regime);
                    bencher.iter(|| rust_e5f4e9cbb1af0f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5F4E9CBB1AF0F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5f4e9cbb1af0f8c(regime);
                    bencher.iter(|| reference_e5f4e9cbb1af0f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54DD93A281BA9AD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54dd93a281ba9ad2(regime);
                    bencher.iter(|| rust_54dd93a281ba9ad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54DD93A281BA9AD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54dd93a281ba9ad2(regime);
                    bencher.iter(|| reference_54dd93a281ba9ad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDEB3BACD2926121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdeb3bacd2926121(regime);
                    bencher.iter(|| rust_fdeb3bacd2926121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDEB3BACD2926121.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdeb3bacd2926121(regime);
                    bencher.iter(|| reference_fdeb3bacd2926121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F618BBAAAFDAE96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f618bbaaafdae96(regime);
                    bencher.iter(|| rust_6f618bbaaafdae96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F618BBAAAFDAE96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f618bbaaafdae96(regime);
                    bencher.iter(|| reference_6f618bbaaafdae96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E767F3159A168C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e767f3159a168c2(regime);
                    bencher.iter(|| rust_9e767f3159a168c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E767F3159A168C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e767f3159a168c2(regime);
                    bencher.iter(|| reference_9e767f3159a168c2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A2CF218666A26670 , REFERENCE_A2CF218666A26670 , RUST_CEF95C28538A9834 , REFERENCE_CEF95C28538A9834 , RUST_29ED5F6D18724209 , REFERENCE_29ED5F6D18724209 , RUST_46AB9497F8261503 , REFERENCE_46AB9497F8261503 , NATIVE_FA08F7428AAE0C83 , RUST_FA08F7428AAE0C83 , REFERENCE_FA08F7428AAE0C83 , NATIVE_8087CD5F3A2137DD , RUST_8087CD5F3A2137DD , REFERENCE_8087CD5F3A2137DD , RUST_F380860E5997A522 , REFERENCE_F380860E5997A522 , RUST_4687097E646292B1 , REFERENCE_4687097E646292B1 , RUST_85D92B32CB05AA65 , REFERENCE_85D92B32CB05AA65 , RUST_995A37CE1D9F7BC4 , REFERENCE_995A37CE1D9F7BC4 , RUST_9B397C799E57C44B , REFERENCE_9B397C799E57C44B , RUST_00BD71ACA62F2635 , REFERENCE_00BD71ACA62F2635 , RUST_70423E5C9EC71C8C , REFERENCE_70423E5C9EC71C8C , RUST_E3DE0B2BAD6C4270 , REFERENCE_E3DE0B2BAD6C4270 , RUST_E5F4E9CBB1AF0F8C , REFERENCE_E5F4E9CBB1AF0F8C , RUST_54DD93A281BA9AD2 , REFERENCE_54DD93A281BA9AD2 , RUST_FDEB3BACD2926121 , REFERENCE_FDEB3BACD2926121 , RUST_6F618BBAAAFDAE96 , REFERENCE_6F618BBAAAFDAE96 , RUST_9E767F3159A168C2 , REFERENCE_9E767F3159A168C2] , } , } ,);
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
