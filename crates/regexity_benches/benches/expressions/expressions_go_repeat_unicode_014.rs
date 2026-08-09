//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_014";
regexity::regex!(Native0, "<https?://[^>]+>", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "<https?://[^>]+>", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "https?:\\/\\/\\S+:\\S+@", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "https?:\\/\\/\\S+:\\S+@", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?U):\\s(?P<value>\\d+)\\s\\((?P<name>.*)\\)",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?U):\\s(?P<value>\\d+)\\s\\((?P<name>.*)\\)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "go1.(\\d*)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "go1.(\\d*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "iface.transport_name = (.*)\\n", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "iface.transport_name = (.*)\\n", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "foo.Bar.*baz", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "foo.Bar.*baz", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "rancherKubernetesEngineConfig.cloudProvider.vsphereCloudProvider.virtualCenter\\[.+\\].password",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "rancherKubernetesEngineConfig.cloudProvider.vsphereCloudProvider.virtualCenter\\[.+\\].password",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\u{2329}([^\u{232a}]+)\u{232a}", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\u{2329}([^\u{232a}]+)\u{232a}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "… (\\d+) lines below …", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "… (\\d+) lines below …", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "♬\\s*([^♯◈❖⛉✓⛿»\\r\\n]+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "♬\\s*([^♯◈❖⛉✓⛿»\\r\\n]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "📺\\s*([^\\n🎞\u{fe0f}🎧]+)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "📺\\s*([^\\n🎞\u{fe0f}🎧]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "🎞\u{fe0f}\\s*([^\\n🎧📦]+)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "🎞\u{fe0f}\\s*([^\\n🎧📦]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "🎧\\s*([^\\n🔊📦]+)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "🎧\\s*([^\\n🔊📦]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "📡\\s*(\\S+)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "📡\\s*(\\S+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "▣\\s*([^✦✧♬\\r\\n]+)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "▣\\s*([^✦✧♬\\r\\n]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "🎥\\s*([^\\n📺🎞\u{fe0f}🎧]+)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "🎥\\s*([^\\n📺🎞\u{fe0f}🎧]+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "百度云网盘资源下载地址[:：]?\\s*", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "百度云网盘资源下载地址[:：]?\\s*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "提取码[:：]?\\s*[a-zA-Z0-9]{4}", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "提取码[:：]?\\s*[a-zA-Z0-9]{4}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "链接[:：]?\\s*https?://pan\\.baidu\\.com/[^\\s]+",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "链接[:：]?\\s*https?://pan\\.baidu\\.com/[^\\s]+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "祝你?生日", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "祝你?生日", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "提取码[:：]\\s*([a-zA-Z0-9]{4})", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "提取码[:：]\\s*([a-zA-Z0-9]{4})", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[\\pL\\pN_]+", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[\\pL\\pN_]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^a-z0-9-]+", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^a-z0-9-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^\\w\\.\\*\\-\\_\\@\\#]+", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^\\w\\.\\*\\-\\_\\@\\#]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(?i)[^a-z0-9\\-_\\+@]+", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(?i)[^a-z0-9\\-_\\+@]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^a-z0-9_ ]+", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^a-z0-9_ ]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^0-9\\-]+", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^0-9\\-]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[ \t\u{3000}]+", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[ \t\u{3000}]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[\\W_]+", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[\\W_]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "[ :|\\r\\n\\t,，。？?/\\x60!！&^%()\\[\\]{}<>*~'\"\\\\=]+",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "[ :|\\r\\n\\t,，。？?/\\x60!！&^%()\\[\\]{}<>*~'\"\\\\=]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^\\w\\.\\*\\-\\+\\=\\#]+", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^\\w\\.\\*\\-\\+\\=\\#]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^a-z0-9_]+", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^a-z0-9_]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15613usize,
        id: "b31fe0d6de9b6822",
        pattern: "<https?://[^>]+>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L12",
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
        index: 13440usize,
        id: "705284d274678bb5",
        pattern: "https?:\\/\\/\\S+:\\S+@",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/elasticsearch/elasticsearch.go",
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
        index: 1423usize,
        id: "9f9505f9186032a4",
        pattern: "(?U):\\s(?P<value>\\d+)\\s\\((?P<name>.*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/minecraft/client.go",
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
        index: 13339usize,
        id: "ab1518517f97b74d",
        pattern: "go1.(\\d*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/htesting/test_helpers.go",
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
        index: 13462usize,
        id: "9279af3f775933d8",
        pattern: "iface.transport_name = (.*)\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/volume/iscsi/iscsi_util.go",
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
        index: 16072usize,
        id: "1b770dba52233e71",
        pattern: "foo.Bar.*baz",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akenejie/tunnneji-tail/blob/b1fbbb4b4e01311f17193855d9776968332c0bb8/util/ctxkey/key_test.go#L100",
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
        index: 16591usize,
        id: "556f04033194da29",
        pattern: "rancherKubernetesEngineConfig.cloudProvider.vsphereCloudProvider.virtualCenter\\[.+\\].password",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kerringtonwells/rancher/blob/1a21d7b790a3644cb203f3dec2ef273c7d1d6ce3/pkg/controllers/management/secretmigrator/clusters.go#L45",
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
        index: 16459usize,
        id: "8a43d9dc8529cdf0",
        pattern: "\u{2329}([^\u{232a}]+)\u{232a}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L274",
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
        index: 16356usize,
        id: "fb93c847858d9539",
        pattern: "… (\\d+) lines below …",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dagger/dagger/blob/106d6283992b470d157c88e7667d88a9fbd01000/dagql/idtui/frontend_pretty_test.go#L1507",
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
        index: 16462usize,
        id: "2a46414e57ffc715",
        pattern: "♬\\s*([^♯◈❖⛉✓⛿»\\r\\n]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L277",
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
        index: 16455usize,
        id: "46ed6c06a81a8ef9",
        pattern: "📺\\s*([^\\n🎞\u{fe0f}🎧]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L270",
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
        index: 16456usize,
        id: "5040d37d14b6092d",
        pattern: "🎞\u{fe0f}\\s*([^\\n🎧📦]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L271",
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
        index: 16457usize,
        id: "73f3774074491ea3",
        pattern: "🎧\\s*([^\\n🔊📦]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L272",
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
        index: 16453usize,
        id: "8dfc354d7847c9aa",
        pattern: "📡\\s*(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L268",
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
        index: 16460usize,
        id: "adb80953b2283b25",
        pattern: "▣\\s*([^✦✧♬\\r\\n]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L275",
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
        index: 16454usize,
        id: "b0018010bcfd8811",
        pattern: "🎥\\s*([^\\n📺🎞\u{fe0f}🎧]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L269",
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
        index: 16400usize,
        id: "644f26fe0d30284a",
        pattern: "百度云网盘资源下载地址[:：]?\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L508",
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
        index: 16402usize,
        id: "a4fa5a900c50b5b1",
        pattern: "提取码[:：]?\\s*[a-zA-Z0-9]{4}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L510",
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
        index: 16401usize,
        id: "d3ecabbb150068c1",
        pattern: "链接[:：]?\\s*https?://pan\\.baidu\\.com/[^\\s]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L509",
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
        index: 16012usize,
        id: "58a559dc5014cc58",
        pattern: "祝你?生日",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L4994",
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
        index: 16397usize,
        id: "b97ad7d761c6949b",
        pattern: "提取码[:：]\\s*([a-zA-Z0-9]{4})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L25",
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
        index: 16100usize,
        id: "25405662b782486d",
        pattern: "[\\pL\\pN_]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/ai/rundown/internal/cli/use_cases.go#L277",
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
        index: 15899usize,
        id: "2b1113e71785dd2d",
        pattern: "[^a-z0-9-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/obot-platform/obot/blob/9650a4c8baab7512b647e501e24f901b19e70e2c/pkg/localagents/skillarchive.go#L23",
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
        index: 6021usize,
        id: "3d53c2bdc597f61e",
        pattern: "[^\\w\\.\\*\\-\\_\\@\\#]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/inflector/inflector.go",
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
        index: 1488usize,
        id: "4a9ba5ab9cf44996",
        pattern: "(?i)[^a-z0-9\\-_\\+@]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/release/upload/upload.go",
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
        index: 15704usize,
        id: "4c8e5709c767e8dd",
        pattern: "[^a-z0-9_ ]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/apps/dashboard/pkg/migration/schemaversion/v19.go#L171",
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
        index: 5909usize,
        id: "597b5dea8710a065",
        pattern: "[^0-9\\-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 15706usize,
        id: "61dd898947944b72",
        pattern: "[ \t\u{3000}]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/parser/parser/text_toc.go#L16",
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
        index: 5635usize,
        id: "622ead78ad1d2fc4",
        pattern: "[\\W_]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/inflector/inflector.go",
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
        index: 15998usize,
        id: "6c50f5e3ffd06a43",
        pattern: "[ :|\\r\\n\\t,，。？?/\\x60!！&^%()\\[\\]{}<>*~'\"\\\\=]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/service/dataset_structure_graph.go#L1167",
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
        index: 6020usize,
        id: "73b18d80236ef4a5",
        pattern: "[^\\w\\.\\*\\-\\+\\=\\#]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/filesystem/file.go",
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
        index: 6073usize,
        id: "79c0e9e62208532b",
        pattern: "[^a-z0-9_]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/cmd/mdatagen/internal/metric.go",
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
    fn setup_rust_b31fe0d6de9b6822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B31FE0D6DE9B6822, GROUP_NAME, "count_rust_https_b31fe0d6de9b6822")]
    #[bench::empty(args = (0usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b31fe0d6de9b6822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b31fe0d6de9b6822)]
    fn rust_b31fe0d6de9b6822(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b31fe0d6de9b6822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b31fe0d6de9b6822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B31FE0D6DE9B6822,
        GROUP_NAME,
        "count_rust_https_b31fe0d6de9b6822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b31fe0d6de9b6822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b31fe0d6de9b6822)]
    fn reference_b31fe0d6de9b6822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b31fe0d6de9b6822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_705284d274678bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_705284D274678BB5,
        GROUP_NAME,
        "count_rust_https_s_s_705284d274678bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_705284d274678bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_705284d274678bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_705284d274678bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_705284d274678bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_705284d274678bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_705284d274678bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_705284d274678bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_705284d274678bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_705284d274678bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_705284d274678bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_705284d274678bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_705284d274678bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_705284d274678bb5)]
    fn rust_705284d274678bb5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_705284d274678bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_705284d274678bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_705284D274678BB5,
        GROUP_NAME,
        "count_rust_https_s_s_705284d274678bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_705284d274678bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_705284d274678bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_705284d274678bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_705284d274678bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_705284d274678bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_705284d274678bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_705284d274678bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_705284d274678bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_705284d274678bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_705284d274678bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_705284d274678bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_705284d274678bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_705284d274678bb5)]
    fn reference_705284d274678bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_705284d274678bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f9505f9186032a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F9505F9186032A4,
        GROUP_NAME,
        "count_rust_u_s_p_value_9f9505f9186032a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f9505f9186032a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f9505f9186032a4)]
    fn rust_9f9505f9186032a4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f9505f9186032a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f9505f9186032a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F9505F9186032A4,
        GROUP_NAME,
        "count_rust_u_s_p_value_9f9505f9186032a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f9505f9186032a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f9505f9186032a4)]
    fn reference_9f9505f9186032a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f9505f9186032a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab1518517f97b74d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB1518517F97B74D, GROUP_NAME, "count_rust_go1_d_ab1518517f97b74d")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab1518517f97b74d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab1518517f97b74d)]
    fn rust_ab1518517f97b74d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab1518517f97b74d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab1518517f97b74d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB1518517F97B74D,
        GROUP_NAME,
        "count_rust_go1_d_ab1518517f97b74d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab1518517f97b74d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab1518517f97b74d)]
    fn reference_ab1518517f97b74d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab1518517f97b74d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9279af3f775933d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9279AF3F775933D8,
        GROUP_NAME,
        "count_rust_iface_transport_name_n_9279af3f775933d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9279af3f775933d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9279af3f775933d8)]
    fn rust_9279af3f775933d8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9279af3f775933d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9279af3f775933d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9279AF3F775933D8,
        GROUP_NAME,
        "count_rust_iface_transport_name_n_9279af3f775933d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9279af3f775933d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9279af3f775933d8)]
    fn reference_9279af3f775933d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9279af3f775933d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b770dba52233e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B770DBA52233E71,
        GROUP_NAME,
        "count_rust_foo_bar_baz_1b770dba52233e71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b770dba52233e71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b770dba52233e71)]
    fn rust_1b770dba52233e71(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b770dba52233e71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b770dba52233e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B770DBA52233E71,
        GROUP_NAME,
        "count_rust_foo_bar_baz_1b770dba52233e71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b770dba52233e71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b770dba52233e71)]
    fn reference_1b770dba52233e71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b770dba52233e71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_556f04033194da29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_556F04033194DA29,
        GROUP_NAME,
        "count_rust_rancherkubernetesengineconfi_556f04033194da29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_556f04033194da29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_556f04033194da29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_556f04033194da29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_556f04033194da29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_556f04033194da29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_556f04033194da29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_556f04033194da29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_556f04033194da29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_556f04033194da29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_556f04033194da29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_556f04033194da29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_556f04033194da29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_556f04033194da29)]
    fn rust_556f04033194da29(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_556f04033194da29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_556f04033194da29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_556F04033194DA29,
        GROUP_NAME,
        "count_rust_rancherkubernetesengineconfi_556f04033194da29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_556f04033194da29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_556f04033194da29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_556f04033194da29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_556f04033194da29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_556f04033194da29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_556f04033194da29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_556f04033194da29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_556f04033194da29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_556f04033194da29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_556f04033194da29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_556f04033194da29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_556f04033194da29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_556f04033194da29)]
    fn reference_556f04033194da29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_556f04033194da29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a43d9dc8529cdf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A43D9DC8529CDF0,
        GROUP_NAME,
        "count_rust_pattern_8a43d9dc8529cdf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a43d9dc8529cdf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a43d9dc8529cdf0)]
    fn rust_8a43d9dc8529cdf0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a43d9dc8529cdf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a43d9dc8529cdf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A43D9DC8529CDF0,
        GROUP_NAME,
        "count_rust_pattern_8a43d9dc8529cdf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a43d9dc8529cdf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a43d9dc8529cdf0)]
    fn reference_8a43d9dc8529cdf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a43d9dc8529cdf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb93c847858d9539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB93C847858D9539,
        GROUP_NAME,
        "count_rust_d_lines_below_fb93c847858d9539"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb93c847858d9539)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb93c847858d9539)]
    fn rust_fb93c847858d9539(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb93c847858d9539"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb93c847858d9539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB93C847858D9539,
        GROUP_NAME,
        "count_rust_d_lines_below_fb93c847858d9539"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb93c847858d9539)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb93c847858d9539)]
    fn reference_fb93c847858d9539(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb93c847858d9539"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a46414e57ffc715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A46414E57FFC715, GROUP_NAME, "count_rust_s_r_n_2a46414e57ffc715")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a46414e57ffc715)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a46414e57ffc715)]
    fn rust_2a46414e57ffc715(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a46414e57ffc715"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a46414e57ffc715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A46414E57FFC715,
        GROUP_NAME,
        "count_rust_s_r_n_2a46414e57ffc715"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a46414e57ffc715)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a46414e57ffc715)]
    fn reference_2a46414e57ffc715(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a46414e57ffc715"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46ed6c06a81a8ef9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46ED6C06A81A8EF9, GROUP_NAME, "count_rust_s_n_46ed6c06a81a8ef9")]
    #[bench::empty(args = (0usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46ed6c06a81a8ef9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46ed6c06a81a8ef9)]
    fn rust_46ed6c06a81a8ef9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46ed6c06a81a8ef9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46ed6c06a81a8ef9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46ED6C06A81A8EF9,
        GROUP_NAME,
        "count_rust_s_n_46ed6c06a81a8ef9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46ed6c06a81a8ef9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46ed6c06a81a8ef9)]
    fn reference_46ed6c06a81a8ef9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46ed6c06a81a8ef9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5040d37d14b6092d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5040D37D14B6092D, GROUP_NAME, "count_rust_s_n_5040d37d14b6092d")]
    #[bench::empty(args = (0usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5040d37d14b6092d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5040d37d14b6092d)]
    fn rust_5040d37d14b6092d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5040d37d14b6092d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5040d37d14b6092d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5040D37D14B6092D,
        GROUP_NAME,
        "count_rust_s_n_5040d37d14b6092d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5040d37d14b6092d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5040d37d14b6092d)]
    fn reference_5040d37d14b6092d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5040d37d14b6092d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73f3774074491ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73F3774074491EA3, GROUP_NAME, "count_rust_s_n_73f3774074491ea3")]
    #[bench::empty(args = (0usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73f3774074491ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73f3774074491ea3)]
    fn rust_73f3774074491ea3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73f3774074491ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73f3774074491ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73F3774074491EA3,
        GROUP_NAME,
        "count_rust_s_n_73f3774074491ea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73f3774074491ea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73f3774074491ea3)]
    fn reference_73f3774074491ea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73f3774074491ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dfc354d7847c9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8DFC354D7847C9AA, GROUP_NAME, "count_rust_s_s_8dfc354d7847c9aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dfc354d7847c9aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dfc354d7847c9aa)]
    fn rust_8dfc354d7847c9aa(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dfc354d7847c9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dfc354d7847c9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DFC354D7847C9AA,
        GROUP_NAME,
        "count_rust_s_s_8dfc354d7847c9aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dfc354d7847c9aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dfc354d7847c9aa)]
    fn reference_8dfc354d7847c9aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dfc354d7847c9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adb80953b2283b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ADB80953B2283B25, GROUP_NAME, "count_rust_s_r_n_adb80953b2283b25")]
    #[bench::empty(args = (0usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adb80953b2283b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adb80953b2283b25)]
    fn rust_adb80953b2283b25(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adb80953b2283b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adb80953b2283b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADB80953B2283B25,
        GROUP_NAME,
        "count_rust_s_r_n_adb80953b2283b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adb80953b2283b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adb80953b2283b25)]
    fn reference_adb80953b2283b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adb80953b2283b25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0018010bcfd8811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B0018010BCFD8811, GROUP_NAME, "count_rust_s_n_b0018010bcfd8811")]
    #[bench::empty(args = (0usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0018010bcfd8811)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0018010bcfd8811)]
    fn rust_b0018010bcfd8811(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0018010bcfd8811"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0018010bcfd8811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0018010BCFD8811,
        GROUP_NAME,
        "count_rust_s_n_b0018010bcfd8811"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0018010bcfd8811)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0018010bcfd8811)]
    fn reference_b0018010bcfd8811(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0018010bcfd8811"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_644f26fe0d30284a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_644F26FE0D30284A, GROUP_NAME, "count_rust_s_644f26fe0d30284a")]
    #[bench::empty(args = (0usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_644f26fe0d30284a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_644f26fe0d30284a)]
    fn rust_644f26fe0d30284a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_644f26fe0d30284a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_644f26fe0d30284a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_644F26FE0D30284A,
        GROUP_NAME,
        "count_rust_s_644f26fe0d30284a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_644f26fe0d30284a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_644f26fe0d30284a)]
    fn reference_644f26fe0d30284a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_644f26fe0d30284a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4fa5a900c50b5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4FA5A900C50B5B1,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a4fa5a900c50b5b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4fa5a900c50b5b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4fa5a900c50b5b1)]
    fn rust_a4fa5a900c50b5b1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4fa5a900c50b5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4fa5a900c50b5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4FA5A900C50B5B1,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a4fa5a900c50b5b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4fa5a900c50b5b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4fa5a900c50b5b1)]
    fn reference_a4fa5a900c50b5b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4fa5a900c50b5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3ecabbb150068c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3ECABBB150068C1,
        GROUP_NAME,
        "count_rust_s_https_pan_baidu_d3ecabbb150068c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3ecabbb150068c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3ecabbb150068c1)]
    fn rust_d3ecabbb150068c1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3ecabbb150068c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3ecabbb150068c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3ECABBB150068C1,
        GROUP_NAME,
        "count_rust_s_https_pan_baidu_d3ecabbb150068c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3ecabbb150068c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3ecabbb150068c1)]
    fn reference_d3ecabbb150068c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3ecabbb150068c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58a559dc5014cc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58A559DC5014CC58,
        GROUP_NAME,
        "count_rust_pattern_58a559dc5014cc58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58a559dc5014cc58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58a559dc5014cc58)]
    fn rust_58a559dc5014cc58(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58a559dc5014cc58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58a559dc5014cc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58A559DC5014CC58,
        GROUP_NAME,
        "count_rust_pattern_58a559dc5014cc58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58a559dc5014cc58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58a559dc5014cc58)]
    fn reference_58a559dc5014cc58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58a559dc5014cc58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b97ad7d761c6949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B97AD7D761C6949B,
        GROUP_NAME,
        "count_rust_s_a_za_z0_b97ad7d761c6949b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b97ad7d761c6949b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b97ad7d761c6949b)]
    fn rust_b97ad7d761c6949b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b97ad7d761c6949b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b97ad7d761c6949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B97AD7D761C6949B,
        GROUP_NAME,
        "count_rust_s_a_za_z0_b97ad7d761c6949b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b97ad7d761c6949b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b97ad7d761c6949b)]
    fn reference_b97ad7d761c6949b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b97ad7d761c6949b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25405662b782486d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_25405662B782486D, GROUP_NAME, "count_rust_pl_pn_25405662b782486d")]
    #[bench::empty(args = (0usize), setup = setup_rust_25405662b782486d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25405662b782486d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25405662b782486d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25405662b782486d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25405662b782486d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25405662b782486d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25405662b782486d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25405662b782486d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25405662b782486d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25405662b782486d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25405662b782486d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25405662b782486d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25405662b782486d)]
    fn rust_25405662b782486d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25405662b782486d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25405662b782486d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25405662B782486D,
        GROUP_NAME,
        "count_rust_pl_pn_25405662b782486d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25405662b782486d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25405662b782486d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25405662b782486d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25405662b782486d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25405662b782486d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25405662b782486d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25405662b782486d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25405662b782486d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25405662b782486d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25405662b782486d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25405662b782486d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25405662b782486d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25405662b782486d)]
    fn reference_25405662b782486d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25405662b782486d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b1113e71785dd2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B1113E71785DD2D,
        GROUP_NAME,
        "count_rust_a_z0_9_2b1113e71785dd2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b1113e71785dd2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b1113e71785dd2d)]
    fn rust_2b1113e71785dd2d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b1113e71785dd2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b1113e71785dd2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B1113E71785DD2D,
        GROUP_NAME,
        "count_rust_a_z0_9_2b1113e71785dd2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b1113e71785dd2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b1113e71785dd2d)]
    fn reference_2b1113e71785dd2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b1113e71785dd2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d53c2bdc597f61e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3D53C2BDC597F61E, GROUP_NAME, "count_rust_w_3d53c2bdc597f61e")]
    #[bench::empty(args = (0usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d53c2bdc597f61e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d53c2bdc597f61e)]
    fn rust_3d53c2bdc597f61e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d53c2bdc597f61e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d53c2bdc597f61e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D53C2BDC597F61E,
        GROUP_NAME,
        "count_rust_w_3d53c2bdc597f61e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d53c2bdc597f61e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d53c2bdc597f61e)]
    fn reference_3d53c2bdc597f61e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d53c2bdc597f61e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a9ba5ab9cf44996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A9BA5AB9CF44996,
        GROUP_NAME,
        "count_rust_i_a_z0_9_4a9ba5ab9cf44996"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a9ba5ab9cf44996)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a9ba5ab9cf44996)]
    fn rust_4a9ba5ab9cf44996(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a9ba5ab9cf44996"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a9ba5ab9cf44996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A9BA5AB9CF44996,
        GROUP_NAME,
        "count_rust_i_a_z0_9_4a9ba5ab9cf44996"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a9ba5ab9cf44996)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a9ba5ab9cf44996)]
    fn reference_4a9ba5ab9cf44996(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a9ba5ab9cf44996"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c8e5709c767e8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C8E5709C767E8DD,
        GROUP_NAME,
        "count_rust_a_z0_9_4c8e5709c767e8dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c8e5709c767e8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c8e5709c767e8dd)]
    fn rust_4c8e5709c767e8dd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c8e5709c767e8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c8e5709c767e8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C8E5709C767E8DD,
        GROUP_NAME,
        "count_rust_a_z0_9_4c8e5709c767e8dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c8e5709c767e8dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c8e5709c767e8dd)]
    fn reference_4c8e5709c767e8dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c8e5709c767e8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_597b5dea8710a065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_597B5DEA8710A065, GROUP_NAME, "count_rust_0_9_597b5dea8710a065")]
    #[bench::empty(args = (0usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::space_run(args = (8usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::alternating(args = (10usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_597b5dea8710a065)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_597b5dea8710a065)]
    fn rust_597b5dea8710a065(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_597b5dea8710a065"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_597b5dea8710a065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_597B5DEA8710A065,
        GROUP_NAME,
        "count_rust_0_9_597b5dea8710a065"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_597b5dea8710a065)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_597b5dea8710a065)]
    fn reference_597b5dea8710a065(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_597b5dea8710a065"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61dd898947944b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61DD898947944B72,
        GROUP_NAME,
        "count_rust_pattern_61dd898947944b72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61dd898947944b72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61dd898947944b72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61dd898947944b72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61dd898947944b72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61dd898947944b72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61dd898947944b72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61dd898947944b72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61dd898947944b72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61dd898947944b72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61dd898947944b72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61dd898947944b72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61dd898947944b72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61dd898947944b72)]
    fn rust_61dd898947944b72(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61dd898947944b72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61dd898947944b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61DD898947944B72,
        GROUP_NAME,
        "count_rust_pattern_61dd898947944b72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61dd898947944b72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61dd898947944b72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61dd898947944b72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61dd898947944b72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61dd898947944b72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61dd898947944b72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61dd898947944b72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61dd898947944b72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61dd898947944b72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61dd898947944b72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61dd898947944b72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61dd898947944b72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61dd898947944b72)]
    fn reference_61dd898947944b72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61dd898947944b72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_622ead78ad1d2fc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_622EAD78AD1D2FC4, GROUP_NAME, "count_rust_w_622ead78ad1d2fc4")]
    #[bench::empty(args = (0usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_622ead78ad1d2fc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_622ead78ad1d2fc4)]
    fn rust_622ead78ad1d2fc4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_622ead78ad1d2fc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_622ead78ad1d2fc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_622EAD78AD1D2FC4,
        GROUP_NAME,
        "count_rust_w_622ead78ad1d2fc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_622ead78ad1d2fc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_622ead78ad1d2fc4)]
    fn reference_622ead78ad1d2fc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_622ead78ad1d2fc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c50f5e3ffd06a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C50F5E3FFD06A43,
        GROUP_NAME,
        "count_rust_r_n_t_x60_6c50f5e3ffd06a43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c50f5e3ffd06a43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c50f5e3ffd06a43)]
    fn rust_6c50f5e3ffd06a43(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c50f5e3ffd06a43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c50f5e3ffd06a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C50F5E3FFD06A43,
        GROUP_NAME,
        "count_rust_r_n_t_x60_6c50f5e3ffd06a43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c50f5e3ffd06a43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c50f5e3ffd06a43)]
    fn reference_6c50f5e3ffd06a43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c50f5e3ffd06a43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73b18d80236ef4a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73B18D80236EF4A5, GROUP_NAME, "count_rust_w_73b18d80236ef4a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73b18d80236ef4a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73b18d80236ef4a5)]
    fn rust_73b18d80236ef4a5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73b18d80236ef4a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73b18d80236ef4a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73B18D80236EF4A5,
        GROUP_NAME,
        "count_rust_w_73b18d80236ef4a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73b18d80236ef4a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73b18d80236ef4a5)]
    fn reference_73b18d80236ef4a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73b18d80236ef4a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79c0e9e62208532b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79C0E9E62208532B,
        GROUP_NAME,
        "count_rust_a_z0_9_79c0e9e62208532b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79c0e9e62208532b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79c0e9e62208532b)]
    fn rust_79c0e9e62208532b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79c0e9e62208532b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79c0e9e62208532b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79C0E9E62208532B,
        GROUP_NAME,
        "count_rust_a_z0_9_79c0e9e62208532b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79c0e9e62208532b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79c0e9e62208532b)]
    fn reference_79c0e9e62208532b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79c0e9e62208532b"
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
                criterion::BenchmarkId::new(RUST_B31FE0D6DE9B6822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b31fe0d6de9b6822(regime);
                    bencher.iter(|| rust_b31fe0d6de9b6822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B31FE0D6DE9B6822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b31fe0d6de9b6822(regime);
                    bencher.iter(|| reference_b31fe0d6de9b6822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_705284D274678BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_705284d274678bb5(regime);
                    bencher.iter(|| rust_705284d274678bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_705284D274678BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_705284d274678bb5(regime);
                    bencher.iter(|| reference_705284d274678bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F9505F9186032A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f9505f9186032a4(regime);
                    bencher.iter(|| rust_9f9505f9186032a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F9505F9186032A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f9505f9186032a4(regime);
                    bencher.iter(|| reference_9f9505f9186032a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB1518517F97B74D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab1518517f97b74d(regime);
                    bencher.iter(|| rust_ab1518517f97b74d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB1518517F97B74D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab1518517f97b74d(regime);
                    bencher.iter(|| reference_ab1518517f97b74d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9279AF3F775933D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9279af3f775933d8(regime);
                    bencher.iter(|| rust_9279af3f775933d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9279AF3F775933D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9279af3f775933d8(regime);
                    bencher.iter(|| reference_9279af3f775933d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B770DBA52233E71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b770dba52233e71(regime);
                    bencher.iter(|| rust_1b770dba52233e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B770DBA52233E71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b770dba52233e71(regime);
                    bencher.iter(|| reference_1b770dba52233e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_556F04033194DA29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_556f04033194da29(regime);
                    bencher.iter(|| rust_556f04033194da29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_556F04033194DA29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_556f04033194da29(regime);
                    bencher.iter(|| reference_556f04033194da29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A43D9DC8529CDF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a43d9dc8529cdf0(regime);
                    bencher.iter(|| rust_8a43d9dc8529cdf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A43D9DC8529CDF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a43d9dc8529cdf0(regime);
                    bencher.iter(|| reference_8a43d9dc8529cdf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB93C847858D9539.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb93c847858d9539(regime);
                    bencher.iter(|| rust_fb93c847858d9539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB93C847858D9539.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb93c847858d9539(regime);
                    bencher.iter(|| reference_fb93c847858d9539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A46414E57FFC715.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a46414e57ffc715(regime);
                    bencher.iter(|| rust_2a46414e57ffc715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A46414E57FFC715.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a46414e57ffc715(regime);
                    bencher.iter(|| reference_2a46414e57ffc715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46ED6C06A81A8EF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46ed6c06a81a8ef9(regime);
                    bencher.iter(|| rust_46ed6c06a81a8ef9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46ED6C06A81A8EF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46ed6c06a81a8ef9(regime);
                    bencher.iter(|| reference_46ed6c06a81a8ef9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5040D37D14B6092D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5040d37d14b6092d(regime);
                    bencher.iter(|| rust_5040d37d14b6092d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5040D37D14B6092D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5040d37d14b6092d(regime);
                    bencher.iter(|| reference_5040d37d14b6092d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73F3774074491EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73f3774074491ea3(regime);
                    bencher.iter(|| rust_73f3774074491ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73F3774074491EA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73f3774074491ea3(regime);
                    bencher.iter(|| reference_73f3774074491ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DFC354D7847C9AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dfc354d7847c9aa(regime);
                    bencher.iter(|| rust_8dfc354d7847c9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DFC354D7847C9AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dfc354d7847c9aa(regime);
                    bencher.iter(|| reference_8dfc354d7847c9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADB80953B2283B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adb80953b2283b25(regime);
                    bencher.iter(|| rust_adb80953b2283b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADB80953B2283B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adb80953b2283b25(regime);
                    bencher.iter(|| reference_adb80953b2283b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0018010BCFD8811.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0018010bcfd8811(regime);
                    bencher.iter(|| rust_b0018010bcfd8811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0018010BCFD8811.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0018010bcfd8811(regime);
                    bencher.iter(|| reference_b0018010bcfd8811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_644F26FE0D30284A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_644f26fe0d30284a(regime);
                    bencher.iter(|| rust_644f26fe0d30284a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_644F26FE0D30284A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_644f26fe0d30284a(regime);
                    bencher.iter(|| reference_644f26fe0d30284a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4FA5A900C50B5B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4fa5a900c50b5b1(regime);
                    bencher.iter(|| rust_a4fa5a900c50b5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4FA5A900C50B5B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4fa5a900c50b5b1(regime);
                    bencher.iter(|| reference_a4fa5a900c50b5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3ECABBB150068C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3ecabbb150068c1(regime);
                    bencher.iter(|| rust_d3ecabbb150068c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3ECABBB150068C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3ecabbb150068c1(regime);
                    bencher.iter(|| reference_d3ecabbb150068c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58A559DC5014CC58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58a559dc5014cc58(regime);
                    bencher.iter(|| rust_58a559dc5014cc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58A559DC5014CC58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58a559dc5014cc58(regime);
                    bencher.iter(|| reference_58a559dc5014cc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B97AD7D761C6949B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b97ad7d761c6949b(regime);
                    bencher.iter(|| rust_b97ad7d761c6949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B97AD7D761C6949B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b97ad7d761c6949b(regime);
                    bencher.iter(|| reference_b97ad7d761c6949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25405662B782486D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25405662b782486d(regime);
                    bencher.iter(|| rust_25405662b782486d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25405662B782486D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25405662b782486d(regime);
                    bencher.iter(|| reference_25405662b782486d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B1113E71785DD2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b1113e71785dd2d(regime);
                    bencher.iter(|| rust_2b1113e71785dd2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B1113E71785DD2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b1113e71785dd2d(regime);
                    bencher.iter(|| reference_2b1113e71785dd2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D53C2BDC597F61E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d53c2bdc597f61e(regime);
                    bencher.iter(|| rust_3d53c2bdc597f61e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D53C2BDC597F61E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d53c2bdc597f61e(regime);
                    bencher.iter(|| reference_3d53c2bdc597f61e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A9BA5AB9CF44996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a9ba5ab9cf44996(regime);
                    bencher.iter(|| rust_4a9ba5ab9cf44996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A9BA5AB9CF44996.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a9ba5ab9cf44996(regime);
                    bencher.iter(|| reference_4a9ba5ab9cf44996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C8E5709C767E8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c8e5709c767e8dd(regime);
                    bencher.iter(|| rust_4c8e5709c767e8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C8E5709C767E8DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c8e5709c767e8dd(regime);
                    bencher.iter(|| reference_4c8e5709c767e8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_597B5DEA8710A065.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_597b5dea8710a065(regime);
                    bencher.iter(|| rust_597b5dea8710a065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_597B5DEA8710A065.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_597b5dea8710a065(regime);
                    bencher.iter(|| reference_597b5dea8710a065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61DD898947944B72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61dd898947944b72(regime);
                    bencher.iter(|| rust_61dd898947944b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61DD898947944B72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61dd898947944b72(regime);
                    bencher.iter(|| reference_61dd898947944b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_622EAD78AD1D2FC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_622ead78ad1d2fc4(regime);
                    bencher.iter(|| rust_622ead78ad1d2fc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_622EAD78AD1D2FC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_622ead78ad1d2fc4(regime);
                    bencher.iter(|| reference_622ead78ad1d2fc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C50F5E3FFD06A43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c50f5e3ffd06a43(regime);
                    bencher.iter(|| rust_6c50f5e3ffd06a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C50F5E3FFD06A43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c50f5e3ffd06a43(regime);
                    bencher.iter(|| reference_6c50f5e3ffd06a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73B18D80236EF4A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73b18d80236ef4a5(regime);
                    bencher.iter(|| rust_73b18d80236ef4a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73B18D80236EF4A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73b18d80236ef4a5(regime);
                    bencher.iter(|| reference_73b18d80236ef4a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79C0E9E62208532B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79c0e9e62208532b(regime);
                    bencher.iter(|| rust_79c0e9e62208532b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79C0E9E62208532B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79c0e9e62208532b(regime);
                    bencher.iter(|| reference_79c0e9e62208532b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B31FE0D6DE9B6822 , REFERENCE_B31FE0D6DE9B6822 , RUST_705284D274678BB5 , REFERENCE_705284D274678BB5 , RUST_9F9505F9186032A4 , REFERENCE_9F9505F9186032A4 , RUST_AB1518517F97B74D , REFERENCE_AB1518517F97B74D , RUST_9279AF3F775933D8 , REFERENCE_9279AF3F775933D8 , RUST_1B770DBA52233E71 , REFERENCE_1B770DBA52233E71 , RUST_556F04033194DA29 , REFERENCE_556F04033194DA29 , RUST_8A43D9DC8529CDF0 , REFERENCE_8A43D9DC8529CDF0 , RUST_FB93C847858D9539 , REFERENCE_FB93C847858D9539 , RUST_2A46414E57FFC715 , REFERENCE_2A46414E57FFC715 , RUST_46ED6C06A81A8EF9 , REFERENCE_46ED6C06A81A8EF9 , RUST_5040D37D14B6092D , REFERENCE_5040D37D14B6092D , RUST_73F3774074491EA3 , REFERENCE_73F3774074491EA3 , RUST_8DFC354D7847C9AA , REFERENCE_8DFC354D7847C9AA , RUST_ADB80953B2283B25 , REFERENCE_ADB80953B2283B25 , RUST_B0018010BCFD8811 , REFERENCE_B0018010BCFD8811 , RUST_644F26FE0D30284A , REFERENCE_644F26FE0D30284A , RUST_A4FA5A900C50B5B1 , REFERENCE_A4FA5A900C50B5B1 , RUST_D3ECABBB150068C1 , REFERENCE_D3ECABBB150068C1 , RUST_58A559DC5014CC58 , REFERENCE_58A559DC5014CC58 , RUST_B97AD7D761C6949B , REFERENCE_B97AD7D761C6949B , RUST_25405662B782486D , REFERENCE_25405662B782486D , RUST_2B1113E71785DD2D , REFERENCE_2B1113E71785DD2D , RUST_3D53C2BDC597F61E , REFERENCE_3D53C2BDC597F61E , RUST_4A9BA5AB9CF44996 , REFERENCE_4A9BA5AB9CF44996 , RUST_4C8E5709C767E8DD , REFERENCE_4C8E5709C767E8DD , RUST_597B5DEA8710A065 , REFERENCE_597B5DEA8710A065 , RUST_61DD898947944B72 , REFERENCE_61DD898947944B72 , RUST_622EAD78AD1D2FC4 , REFERENCE_622EAD78AD1D2FC4 , RUST_6C50F5E3FFD06A43 , REFERENCE_6C50F5E3FFD06A43 , RUST_73B18D80236EF4A5 , REFERENCE_73B18D80236EF4A5 , RUST_79C0E9E62208532B , REFERENCE_79C0E9E62208532B] , } , } ,);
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
