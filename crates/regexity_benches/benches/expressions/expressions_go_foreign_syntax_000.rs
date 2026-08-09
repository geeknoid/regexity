//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_foreign_syntax_000";
regexity::regex!(Native0, "%{(\\w+)}", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "%{\\w+:(\\w+):(ts-\".+\"|t?s?-?\\w+)}",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native6, "(?m)^[ \\t]+({{__hugo_ctx[^\\n]*}})", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native8, "([*[?! \\\\])", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "([\\[][^][]+[\\]]|errKind=[^ ]+) ", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "([^\\\\]|^){([a-zA-Z][\\w.-]+)}", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "([^\\s^{]*)({\\d+...\\d+})?([^\\s^{^/]*)(/[^\\s^{]*)({\\d+...\\d+})?([^\\s]*)",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(\\s*\\[Category:[^]]*\\]\\s*)|(\\s*\\[Co-requisite[^]]*\\]\\s*)|(\\s*\\(\\s*0[Xx][[0-9A-Fa-f_]{9}\\s*\\)\\s*)",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "({?)(?:user|repo|index)+?(}?)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "({[^{}]*(\\*\\*|/)[^{}]*})|\\{\\{|\\}\\}|\\{[^{}]*\\{",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "({{.*\\B)\\.Hostname(\\b[^}]*}})", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "({{.*\\B)\\.PluginName(\\b[^}]*}})", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, ".*{{.*}}.*", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native19, "/{.+\\.\\.\\.}$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "[()[\\]{}|\"'~*?\\\\^!]", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "[/\\\\<>:\"|?*$()+=[\\];#@~,&']", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "[\\000-\\037\\177 \\\\~^:?*[]|", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "[^ \"-:\\<>-\\]_a-~\\p{L}]", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "[^\\w-\\.]", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\$(?i:(?P<named>[_a-z][_a-z0-9]*)|{(?:(?P<braced>[_a-z][_a-z0-9]*(?::?[-+?](.*))?)}|(?P<invalid>)))",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\$\\$?{([\\p{L}\\d\\s\\\\\\-_|.'\":\\/]*)}",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\${([^}]+)}", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\${(\\S+?)}", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\\${[a-zA-Z0-9_\\-\\.]+}", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "\\\\?(?:{[+*sfr]*[0-9,-.]*}|{q(?::s?[0-9,-.]+)?}|{fzf:(?:query|action|prompt)}|{[+*]?f?nf?})",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\\\{([a-zA-Z][\\w.-]+)}", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 418usize,
        id: "8047b8572c2859c5",
        pattern: "%{(\\w+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/parsers/grok/parser.go",
        dialect: "go",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    %{(\\w+)}\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 419usize,
        id: "859ddfcd1fa81d94",
        pattern: "%{\\w+:(\\w+):(ts-\".+\"|t?s?-?\\w+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/parsers/grok/parser.go",
        dialect: "go",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    %{\\w+:(\\w+):(ts-\".+\"|t?s?-?\\w+)}\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 543usize,
        id: "a89e21b84d6ebea4",
        pattern: "((?:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/cgroup/cgroup_linux.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 4: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("regex parse error:\n    ((?:\n     ^\nerror: unclosed group"),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1446usize,
        id: "8ff500603486fc58",
        pattern: "(?i)(?:\\s|^|\\(|\\[)(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 19: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?:\\s|^|\\(|\\[)(\n                      ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1505usize,
        id: "1b4b53c46e8cec3a",
        pattern: "(?i)^(--|__|—",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/mailer/incoming/reply.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 13: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)^(--|__|—\n         ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1566usize,
        id: "fb7084151127153f",
        pattern: "(?i)^>*\\s*(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/mailer/incoming/reply.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 11: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)^>*\\s*(\n              ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1685usize,
        id: "111243fb35300583",
        pattern: "(?m)^[ \\t]+({{__hugo_ctx[^\\n]*}})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/markup/goldmark/hugocontext/hugocontext.go",
        dialect: "go",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?m)^[ \\t]+({{__hugo_ctx[^\\n]*}})\n                ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1745usize,
        id: "8bf8dc6e3c5e6087",
        pattern: "(?s:^(?P<Scheme>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/confmap/expand.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 16: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?s:^(?P<Scheme>\n         ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2291usize,
        id: "91585b87ccd1022b",
        pattern: "([*[?! \\\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/pull/merge.go",
        dialect: "go",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([*[?! \\\\])\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2404usize,
        id: "a32ffddddeaa49e6",
        pattern: "([\\[][^][]+[\\]]|errKind=[^ ]+) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/tmplexec/interface.go",
        dialect: "go",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([\\[][^][]+[\\]]|errKind=[^ ]+) \n            ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2517usize,
        id: "13f41fd0e66803dc",
        pattern: "([^\\\\]|^){([a-zA-Z][\\w.-]+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/modules/caddyhttp/celmatcher.go",
        dialect: "go",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^\\\\]|^){([a-zA-Z][\\w.-]+)}\n              ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2527usize,
        id: "3d583689964a35ee",
        pattern: "([^\\s^{]*)({\\d+...\\d+})?([^\\s^{^/]*)(/[^\\s^{]*)({\\d+...\\d+})?([^\\s]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/admin-handlers.go",
        dialect: "go",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^\\s^{]*)({\\d+...\\d+})?([^\\s^{^/]*)(/[^\\s^{]*)({\\d+...\\d+})?([^\\s]*)\n               ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 15944usize,
        id: "501e26f34412e670",
        pattern: "(\\s*\\[Category:[^]]*\\]\\s*)|(\\s*\\[Co-requisite[^]]*\\]\\s*)|(\\s*\\(\\s*0[Xx][[0-9A-Fa-f_]{9}\\s*\\)\\s*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Pavanmm1762/Task-management/blob/ccaa032d5c40f7afda8e6726237f2a6c0a16bc93/pkg/mod/golang.org/x/arch@v0.3.0/ppc64/ppc64map/map.go#L736",
        dialect: "go",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\s*\\[Category:[^]]*\\]\\s*)|(\\s*\\[Co-requisite[^]]*\\]\\s*)|(\\s*\\(\\s*0[Xx][[0-9A-Fa-f_]{9}\\s*\\)\\s*)\n                                                                           ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 3252usize,
        id: "d68698abc979cae0",
        pattern: "({?)(?:user|repo|index)+?(}?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/validation/helpers.go",
        dialect: "go",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ({?)(?:user|repo|index)+?(}?)\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 3253usize,
        id: "a3ce0377972310cc",
        pattern: "({[^{}]*(\\*\\*|/)[^{}]*})|\\{\\{|\\}\\}|\\{[^{}]*\\{",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/filter/glob.go",
        dialect: "go",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ({[^{}]*(\\*\\*|/)[^{}]*})|\\{\\{|\\}\\}|\\{[^{}]*\\{\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 3254usize,
        id: "571e72f6c8126d21",
        pattern: "({{.*\\B)\\.Hostname(\\b[^}]*}})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/mqtt/mqtt.go",
        dialect: "go",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ({{.*\\B)\\.Hostname(\\b[^}]*}})\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 3255usize,
        id: "926e84ea75a7ec0a",
        pattern: "({{.*\\B)\\.PluginName(\\b[^}]*}})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/mqtt/mqtt.go",
        dialect: "go",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ({{.*\\B)\\.PluginName(\\b[^}]*}})\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 3522usize,
        id: "4ed113d8c705f7f9",
        pattern: ".*{{.*}}.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/applicationset/utils/utils.go",
        dialect: "go",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    .*{{.*}}.*\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 3545usize,
        id: "881298c9f99059a0",
        pattern: ".+\\.(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/patches/patches.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 5: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("regex parse error:\n    .+\\.(\n        ^\nerror: unclosed group"),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 3677usize,
        id: "52939135cc8c2f17",
        pattern: "/{.+\\.\\.\\.}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/router/group.go",
        dialect: "go",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    /{.+\\.\\.\\.}$\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 16192usize,
        id: "aa2b6d8b248da403",
        pattern: "[()[\\]{}|\"'~*?\\\\^!]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/5rahim/seanime/blob/9bdd052afdfc2c2f31293fdb21a27ef8e8bbcce9/internal/goja/goja_bindings/scanner_utils.go#L233",
        dialect: "go",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [()[\\]{}|\"'~*?\\\\^!]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 5470usize,
        id: "d0edab3f72aea52f",
        pattern: "[/\\\\<>:\"|?*$()+=[\\];#@~,&']",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/funcs.go",
        dialect: "go",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [/\\\\<>:\"|?*$()+=[\\];#@~,&']\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 5630usize,
        id: "f477c4f4f975244f",
        pattern: "[\\000-\\037\\177 \\\\~^:?*[]|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/ref.go",
        dialect: "go",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\000-\\037\\177 \\\\~^:?*[]|\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 5849usize,
        id: "84d484936f5371f9",
        pattern: "[^ \"-:\\<>-\\]_a-~\\p{L}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/serializers/graphite/graphite.go",
        dialect: "go",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [^ \"-:\\<>-\\]_a-~\\p{L}]\n          ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 6014usize,
        id: "3b00202ed0bbc521",
        pattern: "[^\\w-\\.]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/web/admin/auths.go",
        dialect: "go",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [^\\w-\\.]\n      ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 6250usize,
        id: "de6a1e6fd3ad3683",
        pattern: "\\$(?i:(?P<named>[_a-z][_a-z0-9]*)|{(?:(?P<braced>[_a-z][_a-z0-9]*(?::?[-+?](.*))?)}|(?P<invalid>)))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/config.go",
        dialect: "go",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\$(?i:(?P<named>[_a-z][_a-z0-9]*)|{(?:(?P<braced>[_a-z][_a-z0-9]*(?::?[-+?](.*))?)}|(?P<invalid>)))\n                                      ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 16442usize,
        id: "e310eb97056c9a22",
        pattern: "\\$\\$?{([\\p{L}\\d\\s\\\\\\-_|.'\":\\/]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/elastic/elastic-agent/blob/a3d3f3de7825283a6dc5e45dbb847be19604d110/internal/pkg/agent/transpiler/vars.go#L20",
        dialect: "go",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\$\\$?{([\\p{L}\\d\\s\\\\\\-_|.'\":\\/]*)}\n          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 15938usize,
        id: "ccf4c4382180965c",
        pattern: "\\${([^}]+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/unbindapp/unbind/blob/b589b67e316e29386919baf0e9c8d216dbfef119/apps/api/internal/services/variables/mutate.go#L226",
        dialect: "go",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\${([^}]+)}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6351usize,
        id: "5880d1ad7b37f407",
        pattern: "\\${(\\S+?)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/java/pom/var.go",
        dialect: "go",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\${(\\S+?)}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 6352usize,
        id: "60224abeef6d6194",
        pattern: "\\${[a-zA-Z0-9_\\-\\.]+}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/args/args.go",
        dialect: "go",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\${[a-zA-Z0-9_\\-\\.]+}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 7501usize,
        id: "6ef3ca8961769723",
        pattern: "\\\\?(?:{[+*sfr]*[0-9,-.]*}|{q(?::s?[0-9,-.]+)?}|{fzf:(?:query|action|prompt)}|{[+*]?f?nf?})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
        dialect: "go",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\\\?(?:{[+*sfr]*[0-9,-.]*}|{q(?::s?[0-9,-.]+)?}|{fzf:(?:query|action|prompt)}|{[+*]?f?nf?})\n          ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7554usize,
        id: "097036d316616f25",
        pattern: "\\\\{([a-zA-Z][\\w.-]+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/modules/caddyhttp/celmatcher.go",
        dialect: "go",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\\\{([a-zA-Z][\\w.-]+)}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_8047b8572c2859c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8047B8572C2859C5, GROUP_NAME, "count_go_w_8047b8572c2859c5")]
    #[bench::empty(args = (0usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8047b8572c2859c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8047b8572c2859c5)]
    fn native_8047b8572c2859c5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8047b8572c2859c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_859ddfcd1fa81d94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_859DDFCD1FA81D94,
        GROUP_NAME,
        "count_go_w_w_ts_t_859ddfcd1fa81d94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::space_run(args = (8usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::alternating(args = (10usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_859ddfcd1fa81d94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_859ddfcd1fa81d94)]
    fn native_859ddfcd1fa81d94(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_859ddfcd1fa81d94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_111243fb35300583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_111243FB35300583,
        GROUP_NAME,
        "count_go_m_t_hugo_ctx_111243fb35300583"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_111243fb35300583)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_111243fb35300583)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_111243fb35300583)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_111243fb35300583)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_111243fb35300583)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_111243fb35300583)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_111243fb35300583)]
    #[bench::zero_run(args = (7usize), setup = setup_native_111243fb35300583)]
    #[bench::space_run(args = (8usize), setup = setup_native_111243fb35300583)]
    #[bench::newline_run(args = (9usize), setup = setup_native_111243fb35300583)]
    #[bench::alternating(args = (10usize), setup = setup_native_111243fb35300583)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_111243fb35300583)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_111243fb35300583)]
    fn native_111243fb35300583(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_111243fb35300583"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91585b87ccd1022b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91585B87CCD1022B,
        GROUP_NAME,
        "count_go_pattern_91585b87ccd1022b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::space_run(args = (8usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::alternating(args = (10usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91585b87ccd1022b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91585b87ccd1022b)]
    fn native_91585b87ccd1022b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91585b87ccd1022b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a32ffddddeaa49e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A32FFDDDDEAA49E6,
        GROUP_NAME,
        "count_go_errkind_a32ffddddeaa49e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a32ffddddeaa49e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a32ffddddeaa49e6)]
    fn native_a32ffddddeaa49e6(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a32ffddddeaa49e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13f41fd0e66803dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13F41FD0E66803DC,
        GROUP_NAME,
        "count_go_a_za_z_w_13f41fd0e66803dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13f41fd0e66803dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13f41fd0e66803dc)]
    fn native_13f41fd0e66803dc(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13f41fd0e66803dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d583689964a35ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D583689964A35EE,
        GROUP_NAME,
        "count_go_s_d_d_s_3d583689964a35ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d583689964a35ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d583689964a35ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d583689964a35ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d583689964a35ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d583689964a35ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d583689964a35ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d583689964a35ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d583689964a35ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d583689964a35ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d583689964a35ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d583689964a35ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d583689964a35ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d583689964a35ee)]
    fn native_3d583689964a35ee(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d583689964a35ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_501e26f34412e670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_501E26F34412E670,
        GROUP_NAME,
        "count_go_s_category_s_s_501e26f34412e670"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_501e26f34412e670)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_501e26f34412e670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_501e26f34412e670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_501e26f34412e670)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_501e26f34412e670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_501e26f34412e670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_501e26f34412e670)]
    #[bench::zero_run(args = (7usize), setup = setup_native_501e26f34412e670)]
    #[bench::space_run(args = (8usize), setup = setup_native_501e26f34412e670)]
    #[bench::newline_run(args = (9usize), setup = setup_native_501e26f34412e670)]
    #[bench::alternating(args = (10usize), setup = setup_native_501e26f34412e670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_501e26f34412e670)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_501e26f34412e670)]
    fn native_501e26f34412e670(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_501e26f34412e670"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d68698abc979cae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D68698ABC979CAE0,
        GROUP_NAME,
        "count_go_user_repo_index_d68698abc979cae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d68698abc979cae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d68698abc979cae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d68698abc979cae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d68698abc979cae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d68698abc979cae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d68698abc979cae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d68698abc979cae0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d68698abc979cae0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d68698abc979cae0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d68698abc979cae0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d68698abc979cae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d68698abc979cae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d68698abc979cae0)]
    fn native_d68698abc979cae0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d68698abc979cae0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3ce0377972310cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3CE0377972310CC,
        GROUP_NAME,
        "count_go_pattern_a3ce0377972310cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3ce0377972310cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3ce0377972310cc)]
    fn native_a3ce0377972310cc(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3ce0377972310cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_571e72f6c8126d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_571E72F6C8126D21,
        GROUP_NAME,
        "count_go_b_hostname_b_571e72f6c8126d21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::space_run(args = (8usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::alternating(args = (10usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_571e72f6c8126d21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_571e72f6c8126d21)]
    fn native_571e72f6c8126d21(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_571e72f6c8126d21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926e84ea75a7ec0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926E84EA75A7EC0A,
        GROUP_NAME,
        "count_go_b_pluginname_b_926e84ea75a7ec0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926e84ea75a7ec0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926e84ea75a7ec0a)]
    fn native_926e84ea75a7ec0a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926e84ea75a7ec0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ed113d8c705f7f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4ED113D8C705F7F9,
        GROUP_NAME,
        "count_go_pattern_4ed113d8c705f7f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ed113d8c705f7f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ed113d8c705f7f9)]
    fn native_4ed113d8c705f7f9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ed113d8c705f7f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52939135cc8c2f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52939135CC8C2F17,
        GROUP_NAME,
        "count_go_pattern_52939135cc8c2f17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::space_run(args = (8usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::alternating(args = (10usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52939135cc8c2f17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52939135cc8c2f17)]
    fn native_52939135cc8c2f17(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52939135cc8c2f17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa2b6d8b248da403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA2B6D8B248DA403,
        GROUP_NAME,
        "count_go_pattern_aa2b6d8b248da403"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa2b6d8b248da403)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa2b6d8b248da403)]
    fn native_aa2b6d8b248da403(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa2b6d8b248da403"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0edab3f72aea52f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0EDAB3F72AEA52F,
        GROUP_NAME,
        "count_go_pattern_d0edab3f72aea52f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0edab3f72aea52f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0edab3f72aea52f)]
    fn native_d0edab3f72aea52f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0edab3f72aea52f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f477c4f4f975244f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F477C4F4F975244F,
        GROUP_NAME,
        "count_go_000_037_177_f477c4f4f975244f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f477c4f4f975244f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f477c4f4f975244f)]
    fn native_f477c4f4f975244f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f477c4f4f975244f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84d484936f5371f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_84D484936F5371F9, GROUP_NAME, "count_go_a_p_l_84d484936f5371f9")]
    #[bench::empty(args = (0usize), setup = setup_native_84d484936f5371f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84d484936f5371f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84d484936f5371f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84d484936f5371f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84d484936f5371f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84d484936f5371f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84d484936f5371f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84d484936f5371f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_84d484936f5371f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84d484936f5371f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_84d484936f5371f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84d484936f5371f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84d484936f5371f9)]
    fn native_84d484936f5371f9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84d484936f5371f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b00202ed0bbc521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3B00202ED0BBC521, GROUP_NAME, "count_go_w_3b00202ed0bbc521")]
    #[bench::empty(args = (0usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b00202ed0bbc521)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b00202ed0bbc521)]
    fn native_3b00202ed0bbc521(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b00202ed0bbc521"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de6a1e6fd3ad3683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE6A1E6FD3AD3683,
        GROUP_NAME,
        "count_go_i_p_named_a_de6a1e6fd3ad3683"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::space_run(args = (8usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::alternating(args = (10usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de6a1e6fd3ad3683)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de6a1e6fd3ad3683)]
    fn native_de6a1e6fd3ad3683(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de6a1e6fd3ad3683"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e310eb97056c9a22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E310EB97056C9A22,
        GROUP_NAME,
        "count_go_p_l_d_s_e310eb97056c9a22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::space_run(args = (8usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::alternating(args = (10usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e310eb97056c9a22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e310eb97056c9a22)]
    fn native_e310eb97056c9a22(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e310eb97056c9a22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccf4c4382180965c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCF4C4382180965C,
        GROUP_NAME,
        "count_go_pattern_ccf4c4382180965c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccf4c4382180965c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccf4c4382180965c)]
    fn native_ccf4c4382180965c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccf4c4382180965c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5880d1ad7b37f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5880D1AD7B37F407, GROUP_NAME, "count_go_s_5880d1ad7b37f407")]
    #[bench::empty(args = (0usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::space_run(args = (8usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::alternating(args = (10usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5880d1ad7b37f407)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5880d1ad7b37f407)]
    fn native_5880d1ad7b37f407(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5880d1ad7b37f407"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60224abeef6d6194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60224ABEEF6D6194,
        GROUP_NAME,
        "count_go_a_za_z0_9_60224abeef6d6194"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60224abeef6d6194)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60224abeef6d6194)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60224abeef6d6194)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60224abeef6d6194)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60224abeef6d6194)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60224abeef6d6194)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60224abeef6d6194)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60224abeef6d6194)]
    #[bench::space_run(args = (8usize), setup = setup_native_60224abeef6d6194)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60224abeef6d6194)]
    #[bench::alternating(args = (10usize), setup = setup_native_60224abeef6d6194)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60224abeef6d6194)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60224abeef6d6194)]
    fn native_60224abeef6d6194(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60224abeef6d6194"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ef3ca8961769723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EF3CA8961769723,
        GROUP_NAME,
        "count_go_sfr_0_9_q_6ef3ca8961769723"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ef3ca8961769723)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ef3ca8961769723)]
    fn native_6ef3ca8961769723(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ef3ca8961769723"
        );
        std::hint::black_box(result)
    }
    fn setup_native_097036d316616f25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_097036D316616F25,
        GROUP_NAME,
        "count_go_a_za_z_w_097036d316616f25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_097036d316616f25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_097036d316616f25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_097036d316616f25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_097036d316616f25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_097036d316616f25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_097036d316616f25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_097036d316616f25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_097036d316616f25)]
    #[bench::space_run(args = (8usize), setup = setup_native_097036d316616f25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_097036d316616f25)]
    #[bench::alternating(args = (10usize), setup = setup_native_097036d316616f25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_097036d316616f25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_097036d316616f25)]
    fn native_097036d316616f25(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_097036d316616f25"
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
                criterion::BenchmarkId::new(NATIVE_8047B8572C2859C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8047b8572c2859c5(regime);
                    bencher.iter(|| native_8047b8572c2859c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_859DDFCD1FA81D94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_859ddfcd1fa81d94(regime);
                    bencher.iter(|| native_859ddfcd1fa81d94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_111243FB35300583.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_111243fb35300583(regime);
                    bencher.iter(|| native_111243fb35300583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91585B87CCD1022B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91585b87ccd1022b(regime);
                    bencher.iter(|| native_91585b87ccd1022b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A32FFDDDDEAA49E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a32ffddddeaa49e6(regime);
                    bencher.iter(|| native_a32ffddddeaa49e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13F41FD0E66803DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13f41fd0e66803dc(regime);
                    bencher.iter(|| native_13f41fd0e66803dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D583689964A35EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d583689964a35ee(regime);
                    bencher.iter(|| native_3d583689964a35ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_501E26F34412E670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_501e26f34412e670(regime);
                    bencher.iter(|| native_501e26f34412e670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D68698ABC979CAE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d68698abc979cae0(regime);
                    bencher.iter(|| native_d68698abc979cae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3CE0377972310CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3ce0377972310cc(regime);
                    bencher.iter(|| native_a3ce0377972310cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_571E72F6C8126D21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_571e72f6c8126d21(regime);
                    bencher.iter(|| native_571e72f6c8126d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926E84EA75A7EC0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926e84ea75a7ec0a(regime);
                    bencher.iter(|| native_926e84ea75a7ec0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4ED113D8C705F7F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ed113d8c705f7f9(regime);
                    bencher.iter(|| native_4ed113d8c705f7f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52939135CC8C2F17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52939135cc8c2f17(regime);
                    bencher.iter(|| native_52939135cc8c2f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA2B6D8B248DA403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa2b6d8b248da403(regime);
                    bencher.iter(|| native_aa2b6d8b248da403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0EDAB3F72AEA52F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0edab3f72aea52f(regime);
                    bencher.iter(|| native_d0edab3f72aea52f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F477C4F4F975244F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f477c4f4f975244f(regime);
                    bencher.iter(|| native_f477c4f4f975244f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84D484936F5371F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84d484936f5371f9(regime);
                    bencher.iter(|| native_84d484936f5371f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B00202ED0BBC521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b00202ed0bbc521(regime);
                    bencher.iter(|| native_3b00202ed0bbc521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE6A1E6FD3AD3683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de6a1e6fd3ad3683(regime);
                    bencher.iter(|| native_de6a1e6fd3ad3683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E310EB97056C9A22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e310eb97056c9a22(regime);
                    bencher.iter(|| native_e310eb97056c9a22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCF4C4382180965C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccf4c4382180965c(regime);
                    bencher.iter(|| native_ccf4c4382180965c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5880D1AD7B37F407.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5880d1ad7b37f407(regime);
                    bencher.iter(|| native_5880d1ad7b37f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60224ABEEF6D6194.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60224abeef6d6194(regime);
                    bencher.iter(|| native_60224abeef6d6194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EF3CA8961769723.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ef3ca8961769723(regime);
                    bencher.iter(|| native_6ef3ca8961769723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_097036D316616F25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_097036d316616f25(regime);
                    bencher.iter(|| native_097036d316616f25(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8047B8572C2859C5 , NATIVE_859DDFCD1FA81D94 , NATIVE_111243FB35300583 , NATIVE_91585B87CCD1022B , NATIVE_A32FFDDDDEAA49E6 , NATIVE_13F41FD0E66803DC , NATIVE_3D583689964A35EE , NATIVE_501E26F34412E670 , NATIVE_D68698ABC979CAE0 , NATIVE_A3CE0377972310CC , NATIVE_571E72F6C8126D21 , NATIVE_926E84EA75A7EC0A , NATIVE_4ED113D8C705F7F9 , NATIVE_52939135CC8C2F17 , NATIVE_AA2B6D8B248DA403 , NATIVE_D0EDAB3F72AEA52F , NATIVE_F477C4F4F975244F , NATIVE_84D484936F5371F9 , NATIVE_3B00202ED0BBC521 , NATIVE_DE6A1E6FD3AD3683 , NATIVE_E310EB97056C9A22 , NATIVE_CCF4C4382180965C , NATIVE_5880D1AD7B37F407 , NATIVE_60224ABEEF6D6194 , NATIVE_6EF3CA8961769723 , NATIVE_097036D316616F25] , } , } ,);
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
