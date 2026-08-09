//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_000";
regexity::regex!(Native0, "([^=]+=\\S+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([^=]+=\\S+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(_{2}[^_]+_{2})", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(_{2}[^_]+_{2})", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\s*0?x)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\s*0?x)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(http[^\\s]+)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(http[^\\s]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(/[\\w\\d\\.]+\\.key)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(/[\\w\\d\\.]+\\.key)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(/[\\w\\d\\.]+\\.crt)", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(/[\\w\\d\\.]+\\.crt)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "('.*?')", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "('.*?')", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\".*?\")", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\".*?\")", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\u{1b}[^m]*m)", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\u{1b}[^m]*m)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(constructor\\([^)]*\\))", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(constructor\\([^)]*\\))", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([^a-z0-9]+)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([^a-z0-9]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([.\\d_]+)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([.\\d_]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "([\\w]+)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "([\\w]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\d{4})", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\d{4})", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(\\d+-\\d+-\\d+)-(.+)\\..*", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(\\d+-\\d+-\\d+)-(.+)\\..*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)(s?([0-9]{1,2}))[ex]", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)(s?([0-9]{1,2}))[ex]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "([^=].*?)=([^,].*?);", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "([^=].*?)=([^,].*?);", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(<[^>]+)\\s+class=\"([^\"]+)\"([^>]*>)",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(<[^>]+)\\s+class=\"([^\"]+)\"([^>]*>)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(id=\"revisionRect\" .* y=)(\"\\d*\")",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(id=\"revisionRect\" .* y=)(\"\\d*\")",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(id=\"revisionText\" .* y=)(\"\\d*\")",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(id=\"revisionText\" .* y=)(\"\\d*\")",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(id=\"leftText\" .* y=)(\"\\d*\")", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(id=\"leftText\" .* y=)(\"\\d*\")", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(id=\"leftRect\" .* y=)(\"\\d*\")", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(id=\"leftRect\" .* y=)(\"\\d*\")", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(<image .* y=)(\"\\d*\")", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(<image .* y=)(\"\\d*\")", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(id=\"revisionRect\" .* width=)(\"\\d*\")",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(id=\"revisionRect\" .* width=)(\"\\d*\")",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(id=\"rightRect\" .* y=)(\"\\d*\")", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(id=\"rightRect\" .* y=)(\"\\d*\")", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(id=\"rightRect\" .* width=)(\"\\d*\")",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(id=\"rightRect\" .* width=)(\"\\d*\")",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(id=\"rightText\" .* y=)(\"\\d*\")", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(id=\"rightText\" .* y=)(\"\\d*\")", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(id=\"titleRect\" .* width=)(\"0\")",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(id=\"titleRect\" .* width=)(\"0\")",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(\\?|&)page=(\\d*)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(\\?|&)page=(\\d*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?:(\\w+)[:=](\\w+))", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?:(\\w+)[:=](\\w+))", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(\\d+)[-_](\\d+)(?:[-_]x)?\\.mdx", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(\\d+)[-_](\\d+)(?:[-_]x)?\\.mdx", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?i)(\\d+)\\s*([hms])", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?i)(\\d+)\\s*([hms])", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2502usize,
        id: "cddac5c620911b21",
        pattern: "([^=]+=\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/parsers/nagios/parser.go",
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
        index: 2985usize,
        id: "de21b0c142b2bdac",
        pattern: "(_{2}[^_]+_{2})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiserver/pkg/cel/escaping.go",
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
        index: 2830usize,
        id: "f8e896855f276e8e",
        pattern: "(\\s*0?x)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/common/socket/splitters.go",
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
        index: 3074usize,
        id: "fd2ea07738d04eba",
        pattern: "(http[^\\s]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/pkg/testhelpers/courier.go",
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
        index: 736usize,
        id: "1fe96ab1a9ce2c1a",
        pattern: "(/[\\w\\d\\.]+\\.key)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddytest/caddytest.go",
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
        index: 735usize,
        id: "613421f2cd4cd5ba",
        pattern: "(/[\\w\\d\\.]+\\.crt)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddytest/caddytest.go",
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
        index: 532usize,
        id: "965f7470cc9710c5",
        pattern: "('.*?')",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/plugins/database/postgresql/postgresql.go",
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
        index: 503usize,
        id: "c2803d4eb461d8f9",
        pattern: "(\".*?\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/plugins/database/postgresql/postgresql.go",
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
        index: 487usize,
        id: "76af862f60640561",
        pattern: "(\u{1b}[^m]*m)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/logger/utils.go",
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
        index: 3030usize,
        id: "7afb2ec68d318332",
        pattern: "(constructor\\([^)]*\\))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/js/devtools/tsgen/parser.go",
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
        index: 2532usize,
        id: "1576b842f995180b",
        pattern: "([^a-z0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/mqtt/homie.go",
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
        index: 2313usize,
        id: "6621c2873ff8e236",
        pattern: "([.\\d_]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/drivers/java/utils.go",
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
        index: 2450usize,
        id: "72c7393a1fa9e3f8",
        pattern: "([\\w]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/drivers/shared/capabilities/defaults.go",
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
        index: 15894usize,
        id: "9555e263cec0aec2",
        pattern: "(\\d{4})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/shandian/shandian.go#L27",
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
        index: 2761usize,
        id: "e89d8ae379501a5a",
        pattern: "(\\d+-\\d+-\\d+)-(.+)\\..*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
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
        index: 15900usize,
        id: "ad18b050f2c0f094",
        pattern: "(?i)(s?([0-9]{1,2}))[ex]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L20",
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
        index: 2503usize,
        id: "a985b9d11fabd364",
        pattern: "([^=].*?)=([^,].*?);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/bucket-replication-utils.go",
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
        index: 785usize,
        id: "1293b6ea3fa28145",
        pattern: "(<[^>]+)\\s+class=\"([^\"]+)\"([^>]*>)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/internal/renderinternal.go",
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
        index: 3100usize,
        id: "090cf0b46c719aa2",
        pattern: "(id=\"revisionRect\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3101usize,
        id: "140e8475a3899241",
        pattern: "(id=\"revisionText\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3098usize,
        id: "70c7ce3eeda3e0a9",
        pattern: "(id=\"leftText\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3097usize,
        id: "7d41604b1faf6f1a",
        pattern: "(id=\"leftRect\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 802usize,
        id: "8f188adc4b3c1d10",
        pattern: "(<image .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3099usize,
        id: "8f7ec86f9bdb7e0b",
        pattern: "(id=\"revisionRect\" .* width=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3104usize,
        id: "b89f45d758d65969",
        pattern: "(id=\"rightRect\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3103usize,
        id: "d266cae4a21b7698",
        pattern: "(id=\"rightRect\" .* width=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3105usize,
        id: "dac262973974782a",
        pattern: "(id=\"rightText\" .* y=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3106usize,
        id: "ab144a8bb155acb2",
        pattern: "(id=\"titleRect\" .* width=)(\"0\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 2648usize,
        id: "daff0d69b296f818",
        pattern: "(\\?|&)page=(\\d*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/search/searcher.go",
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
        index: 867usize,
        id: "cbb9e8ece3fe9724",
        pattern: "(?:(\\w+)[:=](\\w+))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/cmd/abigen/main.go",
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
        index: 2740usize,
        id: "773069befc7cc653",
        pattern: "(\\d+)[-_](\\d+)(?:[-_]x)?\\.mdx",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internal/releaseinfo/release_info.go",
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
        index: 1457usize,
        id: "9904b0f308fbb918",
        pattern: "(?i)(\\d+)\\s*([hms])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/util/time_str.go",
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
    fn setup_rust_cddac5c620911b21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CDDAC5C620911B21, GROUP_NAME, "count_rust_s_cddac5c620911b21")]
    #[bench::empty(args = (0usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cddac5c620911b21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cddac5c620911b21)]
    fn rust_cddac5c620911b21(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cddac5c620911b21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cddac5c620911b21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDDAC5C620911B21,
        GROUP_NAME,
        "count_rust_s_cddac5c620911b21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cddac5c620911b21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cddac5c620911b21)]
    fn reference_cddac5c620911b21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cddac5c620911b21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de21b0c142b2bdac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DE21B0C142B2BDAC, GROUP_NAME, "count_rust_2_2_de21b0c142b2bdac")]
    #[bench::empty(args = (0usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de21b0c142b2bdac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de21b0c142b2bdac)]
    fn rust_de21b0c142b2bdac(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de21b0c142b2bdac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de21b0c142b2bdac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE21B0C142B2BDAC,
        GROUP_NAME,
        "count_rust_2_2_de21b0c142b2bdac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de21b0c142b2bdac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de21b0c142b2bdac)]
    fn reference_de21b0c142b2bdac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de21b0c142b2bdac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8e896855f276e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F8E896855F276E8E, GROUP_NAME, "count_rust_s_0_x_f8e896855f276e8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8e896855f276e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8e896855f276e8e)]
    fn rust_f8e896855f276e8e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8e896855f276e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8e896855f276e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8E896855F276E8E,
        GROUP_NAME,
        "count_rust_s_0_x_f8e896855f276e8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8e896855f276e8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8e896855f276e8e)]
    fn reference_f8e896855f276e8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8e896855f276e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd2ea07738d04eba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD2EA07738D04EBA,
        GROUP_NAME,
        "count_rust_http_s_fd2ea07738d04eba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd2ea07738d04eba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd2ea07738d04eba)]
    fn rust_fd2ea07738d04eba(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd2ea07738d04eba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd2ea07738d04eba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD2EA07738D04EBA,
        GROUP_NAME,
        "count_rust_http_s_fd2ea07738d04eba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd2ea07738d04eba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd2ea07738d04eba)]
    fn reference_fd2ea07738d04eba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd2ea07738d04eba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fe96ab1a9ce2c1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FE96AB1A9CE2C1A,
        GROUP_NAME,
        "count_rust_w_d_key_1fe96ab1a9ce2c1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fe96ab1a9ce2c1a)]
    fn rust_1fe96ab1a9ce2c1a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fe96ab1a9ce2c1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fe96ab1a9ce2c1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FE96AB1A9CE2C1A,
        GROUP_NAME,
        "count_rust_w_d_key_1fe96ab1a9ce2c1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fe96ab1a9ce2c1a)]
    fn reference_1fe96ab1a9ce2c1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fe96ab1a9ce2c1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_613421f2cd4cd5ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_613421F2CD4CD5BA,
        GROUP_NAME,
        "count_rust_w_d_crt_613421f2cd4cd5ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_613421f2cd4cd5ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_613421f2cd4cd5ba)]
    fn rust_613421f2cd4cd5ba(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_613421f2cd4cd5ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_613421f2cd4cd5ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_613421F2CD4CD5BA,
        GROUP_NAME,
        "count_rust_w_d_crt_613421f2cd4cd5ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_613421f2cd4cd5ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_613421f2cd4cd5ba)]
    fn reference_613421f2cd4cd5ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_613421f2cd4cd5ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_965f7470cc9710c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_965F7470CC9710C5,
        GROUP_NAME,
        "count_rust_pattern_965f7470cc9710c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_965f7470cc9710c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_965f7470cc9710c5)]
    fn rust_965f7470cc9710c5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_965f7470cc9710c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_965f7470cc9710c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_965F7470CC9710C5,
        GROUP_NAME,
        "count_rust_pattern_965f7470cc9710c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_965f7470cc9710c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_965f7470cc9710c5)]
    fn reference_965f7470cc9710c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_965f7470cc9710c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2803d4eb461d8f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2803D4EB461D8F9,
        GROUP_NAME,
        "count_rust_pattern_c2803d4eb461d8f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2803d4eb461d8f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2803d4eb461d8f9)]
    fn rust_c2803d4eb461d8f9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2803d4eb461d8f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2803d4eb461d8f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2803D4EB461D8F9,
        GROUP_NAME,
        "count_rust_pattern_c2803d4eb461d8f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2803d4eb461d8f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2803d4eb461d8f9)]
    fn reference_c2803d4eb461d8f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2803d4eb461d8f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76af862f60640561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76AF862F60640561, GROUP_NAME, "count_rust_m_m_76af862f60640561")]
    #[bench::empty(args = (0usize), setup = setup_rust_76af862f60640561)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76af862f60640561)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76af862f60640561)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76af862f60640561)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76af862f60640561)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76af862f60640561)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76af862f60640561)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76af862f60640561)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76af862f60640561)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76af862f60640561)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76af862f60640561)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76af862f60640561)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76af862f60640561)]
    fn rust_76af862f60640561(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76af862f60640561"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76af862f60640561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76AF862F60640561,
        GROUP_NAME,
        "count_rust_m_m_76af862f60640561"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76af862f60640561)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76af862f60640561)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76af862f60640561)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76af862f60640561)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76af862f60640561)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76af862f60640561)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76af862f60640561)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76af862f60640561)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76af862f60640561)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76af862f60640561)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76af862f60640561)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76af862f60640561)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76af862f60640561)]
    fn reference_76af862f60640561(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76af862f60640561"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7afb2ec68d318332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AFB2EC68D318332,
        GROUP_NAME,
        "count_rust_constructor_7afb2ec68d318332"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7afb2ec68d318332)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7afb2ec68d318332)]
    fn rust_7afb2ec68d318332(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7afb2ec68d318332"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7afb2ec68d318332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AFB2EC68D318332,
        GROUP_NAME,
        "count_rust_constructor_7afb2ec68d318332"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7afb2ec68d318332)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7afb2ec68d318332)]
    fn reference_7afb2ec68d318332(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7afb2ec68d318332"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1576b842f995180b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1576B842F995180B,
        GROUP_NAME,
        "count_rust_a_z0_9_1576b842f995180b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1576b842f995180b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1576b842f995180b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1576b842f995180b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1576b842f995180b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1576b842f995180b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1576b842f995180b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1576b842f995180b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1576b842f995180b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1576b842f995180b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1576b842f995180b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1576b842f995180b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1576b842f995180b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1576b842f995180b)]
    fn rust_1576b842f995180b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1576b842f995180b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1576b842f995180b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1576B842F995180B,
        GROUP_NAME,
        "count_rust_a_z0_9_1576b842f995180b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1576b842f995180b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1576b842f995180b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1576b842f995180b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1576b842f995180b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1576b842f995180b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1576b842f995180b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1576b842f995180b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1576b842f995180b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1576b842f995180b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1576b842f995180b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1576b842f995180b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1576b842f995180b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1576b842f995180b)]
    fn reference_1576b842f995180b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1576b842f995180b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6621c2873ff8e236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6621C2873FF8E236, GROUP_NAME, "count_rust_d_6621c2873ff8e236")]
    #[bench::empty(args = (0usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6621c2873ff8e236)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6621c2873ff8e236)]
    fn rust_6621c2873ff8e236(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6621c2873ff8e236"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6621c2873ff8e236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6621C2873FF8E236,
        GROUP_NAME,
        "count_rust_d_6621c2873ff8e236"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6621c2873ff8e236)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6621c2873ff8e236)]
    fn reference_6621c2873ff8e236(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6621c2873ff8e236"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72c7393a1fa9e3f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_72C7393A1FA9E3F8, GROUP_NAME, "count_rust_w_72c7393a1fa9e3f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72c7393a1fa9e3f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72c7393a1fa9e3f8)]
    fn rust_72c7393a1fa9e3f8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72c7393a1fa9e3f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72c7393a1fa9e3f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72C7393A1FA9E3F8,
        GROUP_NAME,
        "count_rust_w_72c7393a1fa9e3f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72c7393a1fa9e3f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72c7393a1fa9e3f8)]
    fn reference_72c7393a1fa9e3f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72c7393a1fa9e3f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9555e263cec0aec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9555E263CEC0AEC2, GROUP_NAME, "count_rust_d_4_9555e263cec0aec2")]
    #[bench::empty(args = (0usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9555e263cec0aec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9555e263cec0aec2)]
    fn rust_9555e263cec0aec2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9555e263cec0aec2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9555e263cec0aec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9555E263CEC0AEC2,
        GROUP_NAME,
        "count_rust_d_4_9555e263cec0aec2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9555e263cec0aec2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9555e263cec0aec2)]
    fn reference_9555e263cec0aec2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9555e263cec0aec2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e89d8ae379501a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E89D8AE379501A5A, GROUP_NAME, "count_rust_d_d_d_e89d8ae379501a5a")]
    #[bench::empty(args = (0usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e89d8ae379501a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e89d8ae379501a5a)]
    fn rust_e89d8ae379501a5a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e89d8ae379501a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e89d8ae379501a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E89D8AE379501A5A,
        GROUP_NAME,
        "count_rust_d_d_d_e89d8ae379501a5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e89d8ae379501a5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e89d8ae379501a5a)]
    fn reference_e89d8ae379501a5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e89d8ae379501a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad18b050f2c0f094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD18B050F2C0F094,
        GROUP_NAME,
        "count_rust_i_s_0_9_ad18b050f2c0f094"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad18b050f2c0f094)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad18b050f2c0f094)]
    fn rust_ad18b050f2c0f094(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad18b050f2c0f094"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad18b050f2c0f094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD18B050F2C0F094,
        GROUP_NAME,
        "count_rust_i_s_0_9_ad18b050f2c0f094"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad18b050f2c0f094)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad18b050f2c0f094)]
    fn reference_ad18b050f2c0f094(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad18b050f2c0f094"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a985b9d11fabd364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A985B9D11FABD364,
        GROUP_NAME,
        "count_rust_pattern_a985b9d11fabd364"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a985b9d11fabd364)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a985b9d11fabd364)]
    fn rust_a985b9d11fabd364(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a985b9d11fabd364"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a985b9d11fabd364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A985B9D11FABD364,
        GROUP_NAME,
        "count_rust_pattern_a985b9d11fabd364"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a985b9d11fabd364)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a985b9d11fabd364)]
    fn reference_a985b9d11fabd364(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a985b9d11fabd364"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1293b6ea3fa28145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1293B6EA3FA28145,
        GROUP_NAME,
        "count_rust_s_class_1293b6ea3fa28145"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1293b6ea3fa28145)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1293b6ea3fa28145)]
    fn rust_1293b6ea3fa28145(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1293b6ea3fa28145"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1293b6ea3fa28145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1293B6EA3FA28145,
        GROUP_NAME,
        "count_rust_s_class_1293b6ea3fa28145"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1293b6ea3fa28145)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1293b6ea3fa28145)]
    fn reference_1293b6ea3fa28145(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1293b6ea3fa28145"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_090cf0b46c719aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_090CF0B46C719AA2,
        GROUP_NAME,
        "count_rust_id_revisionrect_y_d_090cf0b46c719aa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_090cf0b46c719aa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_090cf0b46c719aa2)]
    fn rust_090cf0b46c719aa2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_090cf0b46c719aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_090cf0b46c719aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_090CF0B46C719AA2,
        GROUP_NAME,
        "count_rust_id_revisionrect_y_d_090cf0b46c719aa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_090cf0b46c719aa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_090cf0b46c719aa2)]
    fn reference_090cf0b46c719aa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_090cf0b46c719aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_140e8475a3899241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_140E8475A3899241,
        GROUP_NAME,
        "count_rust_id_revisiontext_y_d_140e8475a3899241"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_140e8475a3899241)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_140e8475a3899241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_140e8475a3899241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_140e8475a3899241)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_140e8475a3899241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_140e8475a3899241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_140e8475a3899241)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_140e8475a3899241)]
    #[bench::space_run(args = (8usize), setup = setup_rust_140e8475a3899241)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_140e8475a3899241)]
    #[bench::alternating(args = (10usize), setup = setup_rust_140e8475a3899241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_140e8475a3899241)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_140e8475a3899241)]
    fn rust_140e8475a3899241(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_140e8475a3899241"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_140e8475a3899241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_140E8475A3899241,
        GROUP_NAME,
        "count_rust_id_revisiontext_y_d_140e8475a3899241"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_140e8475a3899241)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_140e8475a3899241)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_140e8475a3899241)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_140e8475a3899241)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_140e8475a3899241)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_140e8475a3899241)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_140e8475a3899241)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_140e8475a3899241)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_140e8475a3899241)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_140e8475a3899241)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_140e8475a3899241)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_140e8475a3899241)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_140e8475a3899241)]
    fn reference_140e8475a3899241(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_140e8475a3899241"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70c7ce3eeda3e0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70C7CE3EEDA3E0A9,
        GROUP_NAME,
        "count_rust_id_lefttext_y_d_70c7ce3eeda3e0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70c7ce3eeda3e0a9)]
    fn rust_70c7ce3eeda3e0a9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70c7ce3eeda3e0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70c7ce3eeda3e0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70C7CE3EEDA3E0A9,
        GROUP_NAME,
        "count_rust_id_lefttext_y_d_70c7ce3eeda3e0a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70c7ce3eeda3e0a9)]
    fn reference_70c7ce3eeda3e0a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70c7ce3eeda3e0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d41604b1faf6f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D41604B1FAF6F1A,
        GROUP_NAME,
        "count_rust_id_leftrect_y_d_7d41604b1faf6f1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d41604b1faf6f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d41604b1faf6f1a)]
    fn rust_7d41604b1faf6f1a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d41604b1faf6f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d41604b1faf6f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D41604B1FAF6F1A,
        GROUP_NAME,
        "count_rust_id_leftrect_y_d_7d41604b1faf6f1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d41604b1faf6f1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d41604b1faf6f1a)]
    fn reference_7d41604b1faf6f1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d41604b1faf6f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f188adc4b3c1d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F188ADC4B3C1D10,
        GROUP_NAME,
        "count_rust_image_y_d_8f188adc4b3c1d10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f188adc4b3c1d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f188adc4b3c1d10)]
    fn rust_8f188adc4b3c1d10(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f188adc4b3c1d10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f188adc4b3c1d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F188ADC4B3C1D10,
        GROUP_NAME,
        "count_rust_image_y_d_8f188adc4b3c1d10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f188adc4b3c1d10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f188adc4b3c1d10)]
    fn reference_8f188adc4b3c1d10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f188adc4b3c1d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f7ec86f9bdb7e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F7EC86F9BDB7E0B,
        GROUP_NAME,
        "count_rust_id_revisionrect_width_d_8f7ec86f9bdb7e0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f7ec86f9bdb7e0b)]
    fn rust_8f7ec86f9bdb7e0b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f7ec86f9bdb7e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f7ec86f9bdb7e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F7EC86F9BDB7E0B,
        GROUP_NAME,
        "count_rust_id_revisionrect_width_d_8f7ec86f9bdb7e0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f7ec86f9bdb7e0b)]
    fn reference_8f7ec86f9bdb7e0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f7ec86f9bdb7e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b89f45d758d65969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B89F45D758D65969,
        GROUP_NAME,
        "count_rust_id_rightrect_y_d_b89f45d758d65969"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b89f45d758d65969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b89f45d758d65969)]
    fn rust_b89f45d758d65969(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b89f45d758d65969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b89f45d758d65969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B89F45D758D65969,
        GROUP_NAME,
        "count_rust_id_rightrect_y_d_b89f45d758d65969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b89f45d758d65969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b89f45d758d65969)]
    fn reference_b89f45d758d65969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b89f45d758d65969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d266cae4a21b7698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D266CAE4A21B7698,
        GROUP_NAME,
        "count_rust_id_rightrect_width_d_d266cae4a21b7698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d266cae4a21b7698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d266cae4a21b7698)]
    fn rust_d266cae4a21b7698(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d266cae4a21b7698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d266cae4a21b7698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D266CAE4A21B7698,
        GROUP_NAME,
        "count_rust_id_rightrect_width_d_d266cae4a21b7698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d266cae4a21b7698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d266cae4a21b7698)]
    fn reference_d266cae4a21b7698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d266cae4a21b7698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dac262973974782a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAC262973974782A,
        GROUP_NAME,
        "count_rust_id_righttext_y_d_dac262973974782a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dac262973974782a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dac262973974782a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dac262973974782a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dac262973974782a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dac262973974782a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dac262973974782a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dac262973974782a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dac262973974782a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dac262973974782a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dac262973974782a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dac262973974782a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dac262973974782a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dac262973974782a)]
    fn rust_dac262973974782a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dac262973974782a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dac262973974782a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAC262973974782A,
        GROUP_NAME,
        "count_rust_id_righttext_y_d_dac262973974782a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dac262973974782a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dac262973974782a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dac262973974782a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dac262973974782a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dac262973974782a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dac262973974782a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dac262973974782a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dac262973974782a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dac262973974782a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dac262973974782a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dac262973974782a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dac262973974782a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dac262973974782a)]
    fn reference_dac262973974782a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dac262973974782a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab144a8bb155acb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB144A8BB155ACB2,
        GROUP_NAME,
        "count_rust_id_titlerect_width_0_ab144a8bb155acb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab144a8bb155acb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab144a8bb155acb2)]
    fn rust_ab144a8bb155acb2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab144a8bb155acb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab144a8bb155acb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB144A8BB155ACB2,
        GROUP_NAME,
        "count_rust_id_titlerect_width_0_ab144a8bb155acb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab144a8bb155acb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab144a8bb155acb2)]
    fn reference_ab144a8bb155acb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab144a8bb155acb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_daff0d69b296f818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAFF0D69B296F818,
        GROUP_NAME,
        "count_rust_page_d_daff0d69b296f818"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_daff0d69b296f818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_daff0d69b296f818)]
    fn rust_daff0d69b296f818(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_daff0d69b296f818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_daff0d69b296f818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAFF0D69B296F818,
        GROUP_NAME,
        "count_rust_page_d_daff0d69b296f818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_daff0d69b296f818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_daff0d69b296f818)]
    fn reference_daff0d69b296f818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_daff0d69b296f818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbb9e8ece3fe9724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CBB9E8ECE3FE9724, GROUP_NAME, "count_rust_w_w_cbb9e8ece3fe9724")]
    #[bench::empty(args = (0usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbb9e8ece3fe9724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbb9e8ece3fe9724)]
    fn rust_cbb9e8ece3fe9724(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbb9e8ece3fe9724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbb9e8ece3fe9724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBB9E8ECE3FE9724,
        GROUP_NAME,
        "count_rust_w_w_cbb9e8ece3fe9724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbb9e8ece3fe9724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbb9e8ece3fe9724)]
    fn reference_cbb9e8ece3fe9724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbb9e8ece3fe9724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_773069befc7cc653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_773069BEFC7CC653,
        GROUP_NAME,
        "count_rust_d_d_x_mdx_773069befc7cc653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_773069befc7cc653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_773069befc7cc653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_773069befc7cc653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_773069befc7cc653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_773069befc7cc653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_773069befc7cc653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_773069befc7cc653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_773069befc7cc653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_773069befc7cc653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_773069befc7cc653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_773069befc7cc653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_773069befc7cc653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_773069befc7cc653)]
    fn rust_773069befc7cc653(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_773069befc7cc653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773069befc7cc653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773069BEFC7CC653,
        GROUP_NAME,
        "count_rust_d_d_x_mdx_773069befc7cc653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773069befc7cc653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773069befc7cc653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773069befc7cc653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773069befc7cc653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773069befc7cc653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773069befc7cc653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773069befc7cc653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773069befc7cc653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773069befc7cc653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773069befc7cc653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773069befc7cc653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773069befc7cc653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773069befc7cc653)]
    fn reference_773069befc7cc653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773069befc7cc653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9904b0f308fbb918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9904B0F308FBB918,
        GROUP_NAME,
        "count_rust_i_d_s_hms_9904b0f308fbb918"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9904b0f308fbb918)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9904b0f308fbb918)]
    fn rust_9904b0f308fbb918(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9904b0f308fbb918"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9904b0f308fbb918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9904B0F308FBB918,
        GROUP_NAME,
        "count_rust_i_d_s_hms_9904b0f308fbb918"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9904b0f308fbb918)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9904b0f308fbb918)]
    fn reference_9904b0f308fbb918(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9904b0f308fbb918"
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
                criterion::BenchmarkId::new(RUST_CDDAC5C620911B21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cddac5c620911b21(regime);
                    bencher.iter(|| rust_cddac5c620911b21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDDAC5C620911B21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cddac5c620911b21(regime);
                    bencher.iter(|| reference_cddac5c620911b21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE21B0C142B2BDAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de21b0c142b2bdac(regime);
                    bencher.iter(|| rust_de21b0c142b2bdac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE21B0C142B2BDAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de21b0c142b2bdac(regime);
                    bencher.iter(|| reference_de21b0c142b2bdac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8E896855F276E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8e896855f276e8e(regime);
                    bencher.iter(|| rust_f8e896855f276e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8E896855F276E8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8e896855f276e8e(regime);
                    bencher.iter(|| reference_f8e896855f276e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD2EA07738D04EBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd2ea07738d04eba(regime);
                    bencher.iter(|| rust_fd2ea07738d04eba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD2EA07738D04EBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd2ea07738d04eba(regime);
                    bencher.iter(|| reference_fd2ea07738d04eba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FE96AB1A9CE2C1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fe96ab1a9ce2c1a(regime);
                    bencher.iter(|| rust_1fe96ab1a9ce2c1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FE96AB1A9CE2C1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fe96ab1a9ce2c1a(regime);
                    bencher.iter(|| reference_1fe96ab1a9ce2c1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_613421F2CD4CD5BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_613421f2cd4cd5ba(regime);
                    bencher.iter(|| rust_613421f2cd4cd5ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_613421F2CD4CD5BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_613421f2cd4cd5ba(regime);
                    bencher.iter(|| reference_613421f2cd4cd5ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_965F7470CC9710C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_965f7470cc9710c5(regime);
                    bencher.iter(|| rust_965f7470cc9710c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_965F7470CC9710C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_965f7470cc9710c5(regime);
                    bencher.iter(|| reference_965f7470cc9710c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2803D4EB461D8F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2803d4eb461d8f9(regime);
                    bencher.iter(|| rust_c2803d4eb461d8f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2803D4EB461D8F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2803d4eb461d8f9(regime);
                    bencher.iter(|| reference_c2803d4eb461d8f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76AF862F60640561.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76af862f60640561(regime);
                    bencher.iter(|| rust_76af862f60640561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76AF862F60640561.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76af862f60640561(regime);
                    bencher.iter(|| reference_76af862f60640561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AFB2EC68D318332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7afb2ec68d318332(regime);
                    bencher.iter(|| rust_7afb2ec68d318332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AFB2EC68D318332.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7afb2ec68d318332(regime);
                    bencher.iter(|| reference_7afb2ec68d318332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1576B842F995180B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1576b842f995180b(regime);
                    bencher.iter(|| rust_1576b842f995180b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1576B842F995180B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1576b842f995180b(regime);
                    bencher.iter(|| reference_1576b842f995180b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6621C2873FF8E236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6621c2873ff8e236(regime);
                    bencher.iter(|| rust_6621c2873ff8e236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6621C2873FF8E236.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6621c2873ff8e236(regime);
                    bencher.iter(|| reference_6621c2873ff8e236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72C7393A1FA9E3F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72c7393a1fa9e3f8(regime);
                    bencher.iter(|| rust_72c7393a1fa9e3f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72C7393A1FA9E3F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72c7393a1fa9e3f8(regime);
                    bencher.iter(|| reference_72c7393a1fa9e3f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9555E263CEC0AEC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9555e263cec0aec2(regime);
                    bencher.iter(|| rust_9555e263cec0aec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9555E263CEC0AEC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9555e263cec0aec2(regime);
                    bencher.iter(|| reference_9555e263cec0aec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E89D8AE379501A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e89d8ae379501a5a(regime);
                    bencher.iter(|| rust_e89d8ae379501a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E89D8AE379501A5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e89d8ae379501a5a(regime);
                    bencher.iter(|| reference_e89d8ae379501a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD18B050F2C0F094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad18b050f2c0f094(regime);
                    bencher.iter(|| rust_ad18b050f2c0f094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD18B050F2C0F094.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad18b050f2c0f094(regime);
                    bencher.iter(|| reference_ad18b050f2c0f094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A985B9D11FABD364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a985b9d11fabd364(regime);
                    bencher.iter(|| rust_a985b9d11fabd364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A985B9D11FABD364.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a985b9d11fabd364(regime);
                    bencher.iter(|| reference_a985b9d11fabd364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1293B6EA3FA28145.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1293b6ea3fa28145(regime);
                    bencher.iter(|| rust_1293b6ea3fa28145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1293B6EA3FA28145.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1293b6ea3fa28145(regime);
                    bencher.iter(|| reference_1293b6ea3fa28145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_090CF0B46C719AA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_090cf0b46c719aa2(regime);
                    bencher.iter(|| rust_090cf0b46c719aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_090CF0B46C719AA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_090cf0b46c719aa2(regime);
                    bencher.iter(|| reference_090cf0b46c719aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_140E8475A3899241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_140e8475a3899241(regime);
                    bencher.iter(|| rust_140e8475a3899241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_140E8475A3899241.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_140e8475a3899241(regime);
                    bencher.iter(|| reference_140e8475a3899241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70C7CE3EEDA3E0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70c7ce3eeda3e0a9(regime);
                    bencher.iter(|| rust_70c7ce3eeda3e0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70C7CE3EEDA3E0A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70c7ce3eeda3e0a9(regime);
                    bencher.iter(|| reference_70c7ce3eeda3e0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D41604B1FAF6F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d41604b1faf6f1a(regime);
                    bencher.iter(|| rust_7d41604b1faf6f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D41604B1FAF6F1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d41604b1faf6f1a(regime);
                    bencher.iter(|| reference_7d41604b1faf6f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F188ADC4B3C1D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f188adc4b3c1d10(regime);
                    bencher.iter(|| rust_8f188adc4b3c1d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F188ADC4B3C1D10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f188adc4b3c1d10(regime);
                    bencher.iter(|| reference_8f188adc4b3c1d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F7EC86F9BDB7E0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f7ec86f9bdb7e0b(regime);
                    bencher.iter(|| rust_8f7ec86f9bdb7e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F7EC86F9BDB7E0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f7ec86f9bdb7e0b(regime);
                    bencher.iter(|| reference_8f7ec86f9bdb7e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B89F45D758D65969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b89f45d758d65969(regime);
                    bencher.iter(|| rust_b89f45d758d65969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B89F45D758D65969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b89f45d758d65969(regime);
                    bencher.iter(|| reference_b89f45d758d65969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D266CAE4A21B7698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d266cae4a21b7698(regime);
                    bencher.iter(|| rust_d266cae4a21b7698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D266CAE4A21B7698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d266cae4a21b7698(regime);
                    bencher.iter(|| reference_d266cae4a21b7698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAC262973974782A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dac262973974782a(regime);
                    bencher.iter(|| rust_dac262973974782a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAC262973974782A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dac262973974782a(regime);
                    bencher.iter(|| reference_dac262973974782a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB144A8BB155ACB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab144a8bb155acb2(regime);
                    bencher.iter(|| rust_ab144a8bb155acb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB144A8BB155ACB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab144a8bb155acb2(regime);
                    bencher.iter(|| reference_ab144a8bb155acb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAFF0D69B296F818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_daff0d69b296f818(regime);
                    bencher.iter(|| rust_daff0d69b296f818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAFF0D69B296F818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_daff0d69b296f818(regime);
                    bencher.iter(|| reference_daff0d69b296f818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBB9E8ECE3FE9724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbb9e8ece3fe9724(regime);
                    bencher.iter(|| rust_cbb9e8ece3fe9724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBB9E8ECE3FE9724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbb9e8ece3fe9724(regime);
                    bencher.iter(|| reference_cbb9e8ece3fe9724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_773069BEFC7CC653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_773069befc7cc653(regime);
                    bencher.iter(|| rust_773069befc7cc653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773069BEFC7CC653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773069befc7cc653(regime);
                    bencher.iter(|| reference_773069befc7cc653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9904B0F308FBB918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9904b0f308fbb918(regime);
                    bencher.iter(|| rust_9904b0f308fbb918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9904B0F308FBB918.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9904b0f308fbb918(regime);
                    bencher.iter(|| reference_9904b0f308fbb918(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CDDAC5C620911B21 , REFERENCE_CDDAC5C620911B21 , RUST_DE21B0C142B2BDAC , REFERENCE_DE21B0C142B2BDAC , RUST_F8E896855F276E8E , REFERENCE_F8E896855F276E8E , RUST_FD2EA07738D04EBA , REFERENCE_FD2EA07738D04EBA , RUST_1FE96AB1A9CE2C1A , REFERENCE_1FE96AB1A9CE2C1A , RUST_613421F2CD4CD5BA , REFERENCE_613421F2CD4CD5BA , RUST_965F7470CC9710C5 , REFERENCE_965F7470CC9710C5 , RUST_C2803D4EB461D8F9 , REFERENCE_C2803D4EB461D8F9 , RUST_76AF862F60640561 , REFERENCE_76AF862F60640561 , RUST_7AFB2EC68D318332 , REFERENCE_7AFB2EC68D318332 , RUST_1576B842F995180B , REFERENCE_1576B842F995180B , RUST_6621C2873FF8E236 , REFERENCE_6621C2873FF8E236 , RUST_72C7393A1FA9E3F8 , REFERENCE_72C7393A1FA9E3F8 , RUST_9555E263CEC0AEC2 , REFERENCE_9555E263CEC0AEC2 , RUST_E89D8AE379501A5A , REFERENCE_E89D8AE379501A5A , RUST_AD18B050F2C0F094 , REFERENCE_AD18B050F2C0F094 , RUST_A985B9D11FABD364 , REFERENCE_A985B9D11FABD364 , RUST_1293B6EA3FA28145 , REFERENCE_1293B6EA3FA28145 , RUST_090CF0B46C719AA2 , REFERENCE_090CF0B46C719AA2 , RUST_140E8475A3899241 , REFERENCE_140E8475A3899241 , RUST_70C7CE3EEDA3E0A9 , REFERENCE_70C7CE3EEDA3E0A9 , RUST_7D41604B1FAF6F1A , REFERENCE_7D41604B1FAF6F1A , RUST_8F188ADC4B3C1D10 , REFERENCE_8F188ADC4B3C1D10 , RUST_8F7EC86F9BDB7E0B , REFERENCE_8F7EC86F9BDB7E0B , RUST_B89F45D758D65969 , REFERENCE_B89F45D758D65969 , RUST_D266CAE4A21B7698 , REFERENCE_D266CAE4A21B7698 , RUST_DAC262973974782A , REFERENCE_DAC262973974782A , RUST_AB144A8BB155ACB2 , REFERENCE_AB144A8BB155ACB2 , RUST_DAFF0D69B296F818 , REFERENCE_DAFF0D69B296F818 , RUST_CBB9E8ECE3FE9724 , REFERENCE_CBB9E8ECE3FE9724 , RUST_773069BEFC7CC653 , REFERENCE_773069BEFC7CC653 , RUST_9904B0F308FBB918 , REFERENCE_9904B0F308FBB918] , } , } ,);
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
