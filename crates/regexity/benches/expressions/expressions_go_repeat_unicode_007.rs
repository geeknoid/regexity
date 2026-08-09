//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_007";
regexity::regex!(Native0, "`([^`\n]+)`", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "`([^`\n]+)`", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Get-ChildItem -Directory '([^']+)'", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Get-ChildItem -Directory '([^']+)'", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[([^\\]]+)\\]\\([^\\)]+\\)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[([^\\]]+)\\]\\([^\\)]+\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\((\\d+)/\\d+\\)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\((\\d+)/\\d+\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\"([^\"]+)\"\\s+is not valid\\s+\"([^\"]+)\"",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\"([^\"]+)\"\\s+is not valid\\s+\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "tmp_recreate__(\\w+)_id_seq.*", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "tmp_recreate__(\\w+)_id_seq.*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<([^>]+)>;\\s*rel=\"([^\"]+)\"", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<([^>]+)>;\\s*rel=\"([^\"]+)\"", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\[([^\\]]+)\\]\\s*\\n\\s*\\(([^)]+)\\)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\[([^\\]]+)\\]\\s*\\n\\s*\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "@([^\\s@]{1,20})", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "@([^\\s@]{1,20})", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "#(\\d{1,3})", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "#(\\d{1,3})", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\[(.*?)\\]\\((.*?)\\)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[(.*?)\\]\\((.*?)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "### <a name=\"(.*?)\"></a> (.*)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "### <a name=\"(.*?)\"></a> (.*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\[\\[(.*?)\\]\\](\\w*)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\[\\[(.*?)\\]\\](\\w*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\"(.*?)\"", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\"(.*?)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?s)<decision>(.*?)</decision>", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?s)<decision>(.*?)</decision>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<h3>(.*?)</h3>", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<h3>(.*?)</h3>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?s)```tool_call(.*?)```", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?s)```tool_call(.*?)```", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "dir has been modified \\((.*?)\\)", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "dir has been modified \\((.*?)\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?s)\\$\\{\\{(.*?)\\}\\}", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?s)\\$\\{\\{(.*?)\\}\\}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?s)<!-- START MESSAGE TABLE -->(.*?)<!-- END MESSAGE TABLE -->",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?s)<!-- START MESSAGE TABLE -->(.*?)<!-- END MESSAGE TABLE -->",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "<base href=\"(.*?)\">", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "<base href=\"(.*?)\">", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?s)```go\n(.*?)```", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?s)```go\n(.*?)```", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(?s)<reasoning>(.*?)</reasoning>", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(?s)<reasoning>(.*?)</reasoning>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?s)ARRAY JOIN \\[(.*?)\\]\\s+AS\\s+dim",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?s)ARRAY JOIN \\[(.*?)\\]\\s+AS\\s+dim",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?s)<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?s)<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "/([^/]*)\\[([A-Za-z0-9\\-/]*=[^\\[]*)]",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "/([^/]*)\\[([A-Za-z0-9\\-/]*=[^\\[]*)]",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "at <(.*)>: error calling (.*?): runtime error: invalid memory address or nil pointer dereference",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "at <(.*)>: error calling (.*?): runtime error: invalid memory address or nil pointer dereference",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Task in (.*) killed as a result of limit of (.*)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Task in (.*) killed as a result of limit of (.*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "oom-kill:constraint=(.*),nodemask=(.*),cpuset=(.*),mems_allowed=(.*),oom_memcg=(.*),task_memcg=(.*),task=(.*),pid=(.*),uid=(.*)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "oom-kill:constraint=(.*),nodemask=(.*),cpuset=(.*),mems_allowed=(.*),oom_memcg=(.*),task_memcg=(.*),task=(.*),pid=(.*),uid=(.*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "<D:displayname>([^<]*)</D:displayname>",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "<D:displayname>([^<]*)</D:displayname>",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "=\"([^\"+/ ]*)\"", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "=\"([^\"+/ ]*)\"", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\$cur -ne '([^']*)'", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\$cur -ne '([^']*)'", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16234usize,
        id: "f8da051afcc4201b",
        pattern: "`([^`\n]+)`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prismatic-koi/nixos-config/blob/e9394d5eda481cf96e90b620e7b30b0dfdf4b4a5/modules/programs/prism/prism/internal/doclint/tokens.go#L55",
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
        index: 16516usize,
        id: "ff6cd05e1a473c90",
        pattern: "Get-ChildItem -Directory '([^']+)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L120",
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
        index: 7359usize,
        id: "68aea9be97dde06b",
        pattern: "\\[([^\\]]+)\\]\\([^\\)]+\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internal/releaseinfo/release_info.go",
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
        index: 6397usize,
        id: "91a00965b16008b6",
        pattern: "\\((\\d+)/\\d+\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mdstat/mdstat.go",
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
        index: 269usize,
        id: "e649463988e63246",
        pattern: "\"([^\"]+)\"\\s+is not valid\\s+\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/ui/container/container.go",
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
        index: 13812usize,
        id: "bdfb57b7385b4f9b",
        pattern: "tmp_recreate__(\\w+)_id_seq.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modelmigration/v1_14/v175.go",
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
        index: 4254usize,
        id: "ebd5f3b9430b02fb",
        pattern: "<([^>]+)>;\\s*rel=\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/api/client.go",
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
        index: 15948usize,
        id: "2ccae9fb34c007de",
        pattern: "\\[([^\\]]+)\\]\\s*\\n\\s*\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Mr-Nobody-Anonymous/Orion/blob/424b5f87c13850906a4facc47e6c7a23ef37ce7f/source_repositories/infrastructure/ollama/app/tools/browser.go#L330",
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
        index: 16014usize,
        id: "28899e29e10c0186",
        pattern: "@([^\\s@]{1,20})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L5443",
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
        index: 318usize,
        id: "81a1b12f61b384d1",
        pattern: "#(\\d{1,3})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/fichier/api.go",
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
        index: 7323usize,
        id: "b5f82d15c61528e6",
        pattern: "\\[(.*?)\\]\\((.*?)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/internal/anchors.go",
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
        index: 307usize,
        id: "625dbcb8ab58cf88",
        pattern: "### <a name=\"(.*?)\"></a> (.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_scripts/gen-faq-toc.go",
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
        index: 7417usize,
        id: "78d68a593ab1ed11",
        pattern: "\\[\\[(.*?)\\]\\](\\w*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 263usize,
        id: "05fa8675f599f39f",
        pattern: "\"(.*?)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_rdt/intel_rdt.go",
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
        index: 16219usize,
        id: "162c8f66bc240893",
        pattern: "(?s)<decision>(.*?)</decision>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L29",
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
        index: 4395usize,
        id: "1fbcfaedafeecae6",
        pattern: "<h3>(.*?)</h3>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/sugarsync/sugarsync.go",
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
        index: 16123usize,
        id: "2dadfbfae8cef27b",
        pattern: "(?s)```tool_call(.*?)```",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zexadev/gemini-web2api-go/blob/19f7b6a0cbd6537aee9004b64bc2d1f5651e2de0/internal/app/messages.go#L365",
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
        index: 13212usize,
        id: "5592e57ad7aedd76",
        pattern: "dir has been modified \\((.*?)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/modules/client.go",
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
        index: 16626usize,
        id: "60f346fe91f9dafc",
        pattern: "(?s)\\$\\{\\{(.*?)\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/WonderForgeLabs/gooey/blob/a257fc9f7a42a383c847e1fddc3b7e8c50964508/reviewprompt_test.go#L90",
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
        index: 1718usize,
        id: "6c6adc3c28366c5d",
        pattern: "(?s)<!-- START MESSAGE TABLE -->(.*?)<!-- END MESSAGE TABLE -->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/cmd/clidoc/main.go",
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
        index: 4368usize,
        id: "78c1d4e5b6eef610",
        pattern: "<base href=\"(.*?)\">",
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
        index: 16592usize,
        id: "8c0a70f91f7cffb0",
        pattern: "(?s)```go\n(.*?)```",
        engine: "Go regexp (RE2)",
        url: "https://github.com/docker/compose/blob/727fa0e67d952f93757fa5d86d2ff91d96f0ad1b/docs/examples/sdk/sdk_md_test.go#L31",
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
        index: 16218usize,
        id: "a164f3f16e7317a5",
        pattern: "(?s)<reasoning>(.*?)</reasoning>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L28",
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
        index: 16613usize,
        id: "6bbaa4fd790b7a6b",
        pattern: "(?s)ARRAY JOIN \\[(.*?)\\]\\s+AS\\s+dim",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pug-sh/pug/blob/6968d645272b272a38e8e691d3491f1ee7c536c7/internal/core/insights/rollup_test.go#L692",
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
        index: 15745usize,
        id: "45142fb0c20ad9bb",
        pattern: "(?s)<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/model/parsers/laguna.go#L490",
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
        index: 3572usize,
        id: "d1f53e1121c9f353",
        pattern: "/([^/]*)\\[([A-Za-z0-9\\-/]*=[^\\[]*)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/jti_openconfig_telemetry/jti_openconfig_telemetry.go",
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
        index: 13085usize,
        id: "21236a3f1147178e",
        pattern: "at <(.*)>: error calling (.*?): runtime error: invalid memory address or nil pointer dereference",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/common/herrors/errors.go",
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
        index: 5191usize,
        id: "e30945d8a058b29b",
        pattern: "Task in (.*) killed as a result of limit of (.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/third_party/forked/cadvisor/oomparser/oomparser_linux.go",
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
        index: 13601usize,
        id: "275c87a9fd3e05c5",
        pattern: "oom-kill:constraint=(.*),nodemask=(.*),cpuset=(.*),mems_allowed=(.*),oom_memcg=(.*),task_memcg=(.*),task=(.*),pid=(.*),uid=(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/third_party/forked/cadvisor/oomparser/oomparser_linux.go",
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
        index: 16172usize,
        id: "1caffb996a348cd5",
        pattern: "<D:displayname>([^<]*)</D:displayname>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kebZhang/Free5gc-TYcustom/blob/04b036ff997f812f2a9d98262dc9bfc97633533b/xnet/webdav/webdav_test.go#L246",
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
        index: 16090usize,
        id: "2a8778f46fb62cdb",
        pattern: "=\"([^\"+/ ]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DNSControl/dnscontrol/blob/71004334856264a011ddc0258fa2bc6154356028/providers/powerdns/diff.go#L18",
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
        index: 16520usize,
        id: "4cc8731cdd3153bf",
        pattern: "\\$cur -ne '([^']*)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L124",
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
    fn setup_rust_f8da051afcc4201b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8DA051AFCC4201B,
        GROUP_NAME,
        "count_rust_pattern_f8da051afcc4201b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8da051afcc4201b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8da051afcc4201b)]
    fn rust_f8da051afcc4201b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8da051afcc4201b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8da051afcc4201b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8DA051AFCC4201B,
        GROUP_NAME,
        "count_rust_pattern_f8da051afcc4201b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8da051afcc4201b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8da051afcc4201b)]
    fn reference_f8da051afcc4201b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8da051afcc4201b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff6cd05e1a473c90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF6CD05E1A473C90,
        GROUP_NAME,
        "count_rust_get_childitem_directory_ff6cd05e1a473c90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff6cd05e1a473c90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff6cd05e1a473c90)]
    fn rust_ff6cd05e1a473c90(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff6cd05e1a473c90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff6cd05e1a473c90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF6CD05E1A473C90,
        GROUP_NAME,
        "count_rust_get_childitem_directory_ff6cd05e1a473c90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff6cd05e1a473c90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff6cd05e1a473c90)]
    fn reference_ff6cd05e1a473c90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff6cd05e1a473c90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68aea9be97dde06b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68AEA9BE97DDE06B,
        GROUP_NAME,
        "count_rust_pattern_68aea9be97dde06b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68aea9be97dde06b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68aea9be97dde06b)]
    fn rust_68aea9be97dde06b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68aea9be97dde06b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68aea9be97dde06b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68AEA9BE97DDE06B,
        GROUP_NAME,
        "count_rust_pattern_68aea9be97dde06b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68aea9be97dde06b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68aea9be97dde06b)]
    fn reference_68aea9be97dde06b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68aea9be97dde06b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91a00965b16008b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_91A00965B16008B6, GROUP_NAME, "count_rust_d_d_91a00965b16008b6")]
    #[bench::empty(args = (0usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91a00965b16008b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91a00965b16008b6)]
    fn rust_91a00965b16008b6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91a00965b16008b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91a00965b16008b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91A00965B16008B6,
        GROUP_NAME,
        "count_rust_d_d_91a00965b16008b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91a00965b16008b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91a00965b16008b6)]
    fn reference_91a00965b16008b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91a00965b16008b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e649463988e63246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E649463988E63246,
        GROUP_NAME,
        "count_rust_s_is_not_valid_e649463988e63246"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e649463988e63246)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e649463988e63246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e649463988e63246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e649463988e63246)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e649463988e63246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e649463988e63246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e649463988e63246)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e649463988e63246)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e649463988e63246)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e649463988e63246)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e649463988e63246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e649463988e63246)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e649463988e63246)]
    fn rust_e649463988e63246(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e649463988e63246"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e649463988e63246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E649463988E63246,
        GROUP_NAME,
        "count_rust_s_is_not_valid_e649463988e63246"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e649463988e63246)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e649463988e63246)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e649463988e63246)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e649463988e63246)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e649463988e63246)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e649463988e63246)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e649463988e63246)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e649463988e63246)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e649463988e63246)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e649463988e63246)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e649463988e63246)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e649463988e63246)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e649463988e63246)]
    fn reference_e649463988e63246(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e649463988e63246"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdfb57b7385b4f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDFB57B7385B4F9B,
        GROUP_NAME,
        "count_rust_tmp_recreate_w_id_bdfb57b7385b4f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdfb57b7385b4f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdfb57b7385b4f9b)]
    fn rust_bdfb57b7385b4f9b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdfb57b7385b4f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdfb57b7385b4f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDFB57B7385B4F9B,
        GROUP_NAME,
        "count_rust_tmp_recreate_w_id_bdfb57b7385b4f9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdfb57b7385b4f9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdfb57b7385b4f9b)]
    fn reference_bdfb57b7385b4f9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdfb57b7385b4f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebd5f3b9430b02fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBD5F3B9430B02FB, GROUP_NAME, "count_rust_s_rel_ebd5f3b9430b02fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebd5f3b9430b02fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebd5f3b9430b02fb)]
    fn rust_ebd5f3b9430b02fb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebd5f3b9430b02fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebd5f3b9430b02fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBD5F3B9430B02FB,
        GROUP_NAME,
        "count_rust_s_rel_ebd5f3b9430b02fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebd5f3b9430b02fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebd5f3b9430b02fb)]
    fn reference_ebd5f3b9430b02fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebd5f3b9430b02fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ccae9fb34c007de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CCAE9FB34C007DE, GROUP_NAME, "count_rust_s_n_s_2ccae9fb34c007de")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ccae9fb34c007de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ccae9fb34c007de)]
    fn rust_2ccae9fb34c007de(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ccae9fb34c007de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ccae9fb34c007de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CCAE9FB34C007DE,
        GROUP_NAME,
        "count_rust_s_n_s_2ccae9fb34c007de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ccae9fb34c007de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ccae9fb34c007de)]
    fn reference_2ccae9fb34c007de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ccae9fb34c007de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28899e29e10c0186(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28899E29E10C0186,
        GROUP_NAME,
        "count_rust_s_1_20_28899e29e10c0186"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28899e29e10c0186)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28899e29e10c0186)]
    fn rust_28899e29e10c0186(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28899e29e10c0186"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28899e29e10c0186(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28899E29E10C0186,
        GROUP_NAME,
        "count_rust_s_1_20_28899e29e10c0186"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28899e29e10c0186)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28899e29e10c0186)]
    fn reference_28899e29e10c0186(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28899e29e10c0186"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81a1b12f61b384d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81A1B12F61B384D1, GROUP_NAME, "count_rust_d_1_3_81a1b12f61b384d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81a1b12f61b384d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81a1b12f61b384d1)]
    fn rust_81a1b12f61b384d1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81a1b12f61b384d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81a1b12f61b384d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81A1B12F61B384D1,
        GROUP_NAME,
        "count_rust_d_1_3_81a1b12f61b384d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81a1b12f61b384d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81a1b12f61b384d1)]
    fn reference_81a1b12f61b384d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81a1b12f61b384d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f82d15c61528e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5F82D15C61528E6,
        GROUP_NAME,
        "count_rust_pattern_b5f82d15c61528e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f82d15c61528e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f82d15c61528e6)]
    fn rust_b5f82d15c61528e6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f82d15c61528e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f82d15c61528e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F82D15C61528E6,
        GROUP_NAME,
        "count_rust_pattern_b5f82d15c61528e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f82d15c61528e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f82d15c61528e6)]
    fn reference_b5f82d15c61528e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f82d15c61528e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_625dbcb8ab58cf88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_625DBCB8AB58CF88,
        GROUP_NAME,
        "count_rust_a_name_a_625dbcb8ab58cf88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_625dbcb8ab58cf88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_625dbcb8ab58cf88)]
    fn rust_625dbcb8ab58cf88(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_625dbcb8ab58cf88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_625dbcb8ab58cf88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_625DBCB8AB58CF88,
        GROUP_NAME,
        "count_rust_a_name_a_625dbcb8ab58cf88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_625dbcb8ab58cf88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_625dbcb8ab58cf88)]
    fn reference_625dbcb8ab58cf88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_625dbcb8ab58cf88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78d68a593ab1ed11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_78D68A593AB1ED11, GROUP_NAME, "count_rust_w_78d68a593ab1ed11")]
    #[bench::empty(args = (0usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78d68a593ab1ed11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78d68a593ab1ed11)]
    fn rust_78d68a593ab1ed11(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78d68a593ab1ed11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78d68a593ab1ed11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78D68A593AB1ED11,
        GROUP_NAME,
        "count_rust_w_78d68a593ab1ed11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78d68a593ab1ed11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78d68a593ab1ed11)]
    fn reference_78d68a593ab1ed11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78d68a593ab1ed11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05fa8675f599f39f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05FA8675F599F39F,
        GROUP_NAME,
        "count_rust_pattern_05fa8675f599f39f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05fa8675f599f39f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05fa8675f599f39f)]
    fn rust_05fa8675f599f39f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05fa8675f599f39f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05fa8675f599f39f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05FA8675F599F39F,
        GROUP_NAME,
        "count_rust_pattern_05fa8675f599f39f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05fa8675f599f39f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05fa8675f599f39f)]
    fn reference_05fa8675f599f39f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05fa8675f599f39f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_162c8f66bc240893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_162C8F66BC240893,
        GROUP_NAME,
        "count_rust_s_decision_decision_162c8f66bc240893"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::space_run(args = (8usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::alternating(args = (10usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_162c8f66bc240893)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_162c8f66bc240893)]
    fn rust_162c8f66bc240893(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_162c8f66bc240893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_162c8f66bc240893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_162C8F66BC240893,
        GROUP_NAME,
        "count_rust_s_decision_decision_162c8f66bc240893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_162c8f66bc240893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_162c8f66bc240893)]
    fn reference_162c8f66bc240893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_162c8f66bc240893"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fbcfaedafeecae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1FBCFAEDAFEECAE6, GROUP_NAME, "count_rust_h3_h3_1fbcfaedafeecae6")]
    #[bench::empty(args = (0usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fbcfaedafeecae6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fbcfaedafeecae6)]
    fn rust_1fbcfaedafeecae6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fbcfaedafeecae6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fbcfaedafeecae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FBCFAEDAFEECAE6,
        GROUP_NAME,
        "count_rust_h3_h3_1fbcfaedafeecae6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fbcfaedafeecae6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fbcfaedafeecae6)]
    fn reference_1fbcfaedafeecae6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fbcfaedafeecae6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dadfbfae8cef27b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DADFBFAE8CEF27B,
        GROUP_NAME,
        "count_rust_s_tool_call_2dadfbfae8cef27b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dadfbfae8cef27b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dadfbfae8cef27b)]
    fn rust_2dadfbfae8cef27b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dadfbfae8cef27b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dadfbfae8cef27b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DADFBFAE8CEF27B,
        GROUP_NAME,
        "count_rust_s_tool_call_2dadfbfae8cef27b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dadfbfae8cef27b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dadfbfae8cef27b)]
    fn reference_2dadfbfae8cef27b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dadfbfae8cef27b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5592e57ad7aedd76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5592E57AD7AEDD76,
        GROUP_NAME,
        "count_rust_dir_has_been_modified_5592e57ad7aedd76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5592e57ad7aedd76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5592e57ad7aedd76)]
    fn rust_5592e57ad7aedd76(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5592e57ad7aedd76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5592e57ad7aedd76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5592E57AD7AEDD76,
        GROUP_NAME,
        "count_rust_dir_has_been_modified_5592e57ad7aedd76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5592e57ad7aedd76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5592e57ad7aedd76)]
    fn reference_5592e57ad7aedd76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5592e57ad7aedd76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60f346fe91f9dafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_60F346FE91F9DAFC, GROUP_NAME, "count_rust_s_60f346fe91f9dafc")]
    #[bench::empty(args = (0usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60f346fe91f9dafc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60f346fe91f9dafc)]
    fn rust_60f346fe91f9dafc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60f346fe91f9dafc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60f346fe91f9dafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60F346FE91F9DAFC,
        GROUP_NAME,
        "count_rust_s_60f346fe91f9dafc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60f346fe91f9dafc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60f346fe91f9dafc)]
    fn reference_60f346fe91f9dafc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60f346fe91f9dafc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c6adc3c28366c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C6ADC3C28366C5D,
        GROUP_NAME,
        "count_rust_s_start_message_table_6c6adc3c28366c5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c6adc3c28366c5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c6adc3c28366c5d)]
    fn rust_6c6adc3c28366c5d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c6adc3c28366c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c6adc3c28366c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C6ADC3C28366C5D,
        GROUP_NAME,
        "count_rust_s_start_message_table_6c6adc3c28366c5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c6adc3c28366c5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c6adc3c28366c5d)]
    fn reference_6c6adc3c28366c5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c6adc3c28366c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78c1d4e5b6eef610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78C1D4E5B6EEF610,
        GROUP_NAME,
        "count_rust_base_href_78c1d4e5b6eef610"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78c1d4e5b6eef610)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78c1d4e5b6eef610)]
    fn rust_78c1d4e5b6eef610(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78c1d4e5b6eef610"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78c1d4e5b6eef610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78C1D4E5B6EEF610,
        GROUP_NAME,
        "count_rust_base_href_78c1d4e5b6eef610"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78c1d4e5b6eef610)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78c1d4e5b6eef610)]
    fn reference_78c1d4e5b6eef610(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78c1d4e5b6eef610"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c0a70f91f7cffb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C0A70F91F7CFFB0, GROUP_NAME, "count_rust_s_go_8c0a70f91f7cffb0")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c0a70f91f7cffb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c0a70f91f7cffb0)]
    fn rust_8c0a70f91f7cffb0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c0a70f91f7cffb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c0a70f91f7cffb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C0A70F91F7CFFB0,
        GROUP_NAME,
        "count_rust_s_go_8c0a70f91f7cffb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c0a70f91f7cffb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c0a70f91f7cffb0)]
    fn reference_8c0a70f91f7cffb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c0a70f91f7cffb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a164f3f16e7317a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A164F3F16E7317A5,
        GROUP_NAME,
        "count_rust_s_reasoning_reasoning_a164f3f16e7317a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a164f3f16e7317a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a164f3f16e7317a5)]
    fn rust_a164f3f16e7317a5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a164f3f16e7317a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a164f3f16e7317a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A164F3F16E7317A5,
        GROUP_NAME,
        "count_rust_s_reasoning_reasoning_a164f3f16e7317a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a164f3f16e7317a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a164f3f16e7317a5)]
    fn reference_a164f3f16e7317a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a164f3f16e7317a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bbaa4fd790b7a6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BBAA4FD790B7A6B,
        GROUP_NAME,
        "count_rust_s_array_join_s_6bbaa4fd790b7a6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bbaa4fd790b7a6b)]
    fn rust_6bbaa4fd790b7a6b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bbaa4fd790b7a6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bbaa4fd790b7a6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BBAA4FD790B7A6B,
        GROUP_NAME,
        "count_rust_s_array_join_s_6bbaa4fd790b7a6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bbaa4fd790b7a6b)]
    fn reference_6bbaa4fd790b7a6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bbaa4fd790b7a6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45142fb0c20ad9bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45142FB0C20AD9BB,
        GROUP_NAME,
        "count_rust_s_arg_key_arg_45142fb0c20ad9bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45142fb0c20ad9bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45142fb0c20ad9bb)]
    fn rust_45142fb0c20ad9bb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45142fb0c20ad9bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45142fb0c20ad9bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45142FB0C20AD9BB,
        GROUP_NAME,
        "count_rust_s_arg_key_arg_45142fb0c20ad9bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45142fb0c20ad9bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45142fb0c20ad9bb)]
    fn reference_45142fb0c20ad9bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45142fb0c20ad9bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1f53e1121c9f353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1F53E1121C9F353,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d1f53e1121c9f353"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1f53e1121c9f353)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1f53e1121c9f353)]
    fn rust_d1f53e1121c9f353(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1f53e1121c9f353"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1f53e1121c9f353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1F53E1121C9F353,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d1f53e1121c9f353"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1f53e1121c9f353)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1f53e1121c9f353)]
    fn reference_d1f53e1121c9f353(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1f53e1121c9f353"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21236a3f1147178e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21236A3F1147178E,
        GROUP_NAME,
        "count_rust_at_error_calling_runtime_21236a3f1147178e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21236a3f1147178e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21236a3f1147178e)]
    fn rust_21236a3f1147178e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21236a3f1147178e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21236a3f1147178e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21236A3F1147178E,
        GROUP_NAME,
        "count_rust_at_error_calling_runtime_21236a3f1147178e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21236a3f1147178e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21236a3f1147178e)]
    fn reference_21236a3f1147178e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21236a3f1147178e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e30945d8a058b29b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E30945D8A058B29B,
        GROUP_NAME,
        "count_rust_task_in_killed_as_e30945d8a058b29b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e30945d8a058b29b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e30945d8a058b29b)]
    fn rust_e30945d8a058b29b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e30945d8a058b29b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e30945d8a058b29b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E30945D8A058B29B,
        GROUP_NAME,
        "count_rust_task_in_killed_as_e30945d8a058b29b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e30945d8a058b29b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e30945d8a058b29b)]
    fn reference_e30945d8a058b29b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e30945d8a058b29b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_275c87a9fd3e05c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_275C87A9FD3E05C5,
        GROUP_NAME,
        "count_rust_oom_kill_constraint_nodemask_275c87a9fd3e05c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_275c87a9fd3e05c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_275c87a9fd3e05c5)]
    fn rust_275c87a9fd3e05c5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_275c87a9fd3e05c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_275c87a9fd3e05c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_275C87A9FD3E05C5,
        GROUP_NAME,
        "count_rust_oom_kill_constraint_nodemask_275c87a9fd3e05c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_275c87a9fd3e05c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_275c87a9fd3e05c5)]
    fn reference_275c87a9fd3e05c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_275c87a9fd3e05c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1caffb996a348cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CAFFB996A348CD5,
        GROUP_NAME,
        "count_rust_d_displayname_d_displayname_1caffb996a348cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1caffb996a348cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1caffb996a348cd5)]
    fn rust_1caffb996a348cd5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1caffb996a348cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1caffb996a348cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CAFFB996A348CD5,
        GROUP_NAME,
        "count_rust_d_displayname_d_displayname_1caffb996a348cd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1caffb996a348cd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1caffb996a348cd5)]
    fn reference_1caffb996a348cd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1caffb996a348cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a8778f46fb62cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A8778F46FB62CDB,
        GROUP_NAME,
        "count_rust_pattern_2a8778f46fb62cdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a8778f46fb62cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a8778f46fb62cdb)]
    fn rust_2a8778f46fb62cdb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a8778f46fb62cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a8778f46fb62cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A8778F46FB62CDB,
        GROUP_NAME,
        "count_rust_pattern_2a8778f46fb62cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a8778f46fb62cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a8778f46fb62cdb)]
    fn reference_2a8778f46fb62cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a8778f46fb62cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cc8731cdd3153bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CC8731CDD3153BF,
        GROUP_NAME,
        "count_rust_cur_ne_4cc8731cdd3153bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cc8731cdd3153bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cc8731cdd3153bf)]
    fn rust_4cc8731cdd3153bf(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cc8731cdd3153bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cc8731cdd3153bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CC8731CDD3153BF,
        GROUP_NAME,
        "count_rust_cur_ne_4cc8731cdd3153bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cc8731cdd3153bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cc8731cdd3153bf)]
    fn reference_4cc8731cdd3153bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cc8731cdd3153bf"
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
                criterion::BenchmarkId::new(RUST_F8DA051AFCC4201B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8da051afcc4201b(regime);
                    bencher.iter(|| rust_f8da051afcc4201b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8DA051AFCC4201B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8da051afcc4201b(regime);
                    bencher.iter(|| reference_f8da051afcc4201b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF6CD05E1A473C90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff6cd05e1a473c90(regime);
                    bencher.iter(|| rust_ff6cd05e1a473c90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF6CD05E1A473C90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff6cd05e1a473c90(regime);
                    bencher.iter(|| reference_ff6cd05e1a473c90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68AEA9BE97DDE06B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68aea9be97dde06b(regime);
                    bencher.iter(|| rust_68aea9be97dde06b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68AEA9BE97DDE06B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68aea9be97dde06b(regime);
                    bencher.iter(|| reference_68aea9be97dde06b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91A00965B16008B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91a00965b16008b6(regime);
                    bencher.iter(|| rust_91a00965b16008b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91A00965B16008B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91a00965b16008b6(regime);
                    bencher.iter(|| reference_91a00965b16008b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E649463988E63246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e649463988e63246(regime);
                    bencher.iter(|| rust_e649463988e63246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E649463988E63246.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e649463988e63246(regime);
                    bencher.iter(|| reference_e649463988e63246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDFB57B7385B4F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdfb57b7385b4f9b(regime);
                    bencher.iter(|| rust_bdfb57b7385b4f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDFB57B7385B4F9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdfb57b7385b4f9b(regime);
                    bencher.iter(|| reference_bdfb57b7385b4f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBD5F3B9430B02FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebd5f3b9430b02fb(regime);
                    bencher.iter(|| rust_ebd5f3b9430b02fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBD5F3B9430B02FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebd5f3b9430b02fb(regime);
                    bencher.iter(|| reference_ebd5f3b9430b02fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CCAE9FB34C007DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ccae9fb34c007de(regime);
                    bencher.iter(|| rust_2ccae9fb34c007de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CCAE9FB34C007DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ccae9fb34c007de(regime);
                    bencher.iter(|| reference_2ccae9fb34c007de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28899E29E10C0186.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28899e29e10c0186(regime);
                    bencher.iter(|| rust_28899e29e10c0186(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28899E29E10C0186.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28899e29e10c0186(regime);
                    bencher.iter(|| reference_28899e29e10c0186(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81A1B12F61B384D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81a1b12f61b384d1(regime);
                    bencher.iter(|| rust_81a1b12f61b384d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81A1B12F61B384D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81a1b12f61b384d1(regime);
                    bencher.iter(|| reference_81a1b12f61b384d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F82D15C61528E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f82d15c61528e6(regime);
                    bencher.iter(|| rust_b5f82d15c61528e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F82D15C61528E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f82d15c61528e6(regime);
                    bencher.iter(|| reference_b5f82d15c61528e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_625DBCB8AB58CF88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_625dbcb8ab58cf88(regime);
                    bencher.iter(|| rust_625dbcb8ab58cf88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_625DBCB8AB58CF88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_625dbcb8ab58cf88(regime);
                    bencher.iter(|| reference_625dbcb8ab58cf88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78D68A593AB1ED11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78d68a593ab1ed11(regime);
                    bencher.iter(|| rust_78d68a593ab1ed11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78D68A593AB1ED11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78d68a593ab1ed11(regime);
                    bencher.iter(|| reference_78d68a593ab1ed11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05FA8675F599F39F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05fa8675f599f39f(regime);
                    bencher.iter(|| rust_05fa8675f599f39f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05FA8675F599F39F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05fa8675f599f39f(regime);
                    bencher.iter(|| reference_05fa8675f599f39f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_162C8F66BC240893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_162c8f66bc240893(regime);
                    bencher.iter(|| rust_162c8f66bc240893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_162C8F66BC240893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_162c8f66bc240893(regime);
                    bencher.iter(|| reference_162c8f66bc240893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FBCFAEDAFEECAE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fbcfaedafeecae6(regime);
                    bencher.iter(|| rust_1fbcfaedafeecae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FBCFAEDAFEECAE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fbcfaedafeecae6(regime);
                    bencher.iter(|| reference_1fbcfaedafeecae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DADFBFAE8CEF27B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dadfbfae8cef27b(regime);
                    bencher.iter(|| rust_2dadfbfae8cef27b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DADFBFAE8CEF27B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dadfbfae8cef27b(regime);
                    bencher.iter(|| reference_2dadfbfae8cef27b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5592E57AD7AEDD76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5592e57ad7aedd76(regime);
                    bencher.iter(|| rust_5592e57ad7aedd76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5592E57AD7AEDD76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5592e57ad7aedd76(regime);
                    bencher.iter(|| reference_5592e57ad7aedd76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60F346FE91F9DAFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60f346fe91f9dafc(regime);
                    bencher.iter(|| rust_60f346fe91f9dafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60F346FE91F9DAFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60f346fe91f9dafc(regime);
                    bencher.iter(|| reference_60f346fe91f9dafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C6ADC3C28366C5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c6adc3c28366c5d(regime);
                    bencher.iter(|| rust_6c6adc3c28366c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C6ADC3C28366C5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c6adc3c28366c5d(regime);
                    bencher.iter(|| reference_6c6adc3c28366c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78C1D4E5B6EEF610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78c1d4e5b6eef610(regime);
                    bencher.iter(|| rust_78c1d4e5b6eef610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78C1D4E5B6EEF610.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78c1d4e5b6eef610(regime);
                    bencher.iter(|| reference_78c1d4e5b6eef610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C0A70F91F7CFFB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c0a70f91f7cffb0(regime);
                    bencher.iter(|| rust_8c0a70f91f7cffb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C0A70F91F7CFFB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c0a70f91f7cffb0(regime);
                    bencher.iter(|| reference_8c0a70f91f7cffb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A164F3F16E7317A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a164f3f16e7317a5(regime);
                    bencher.iter(|| rust_a164f3f16e7317a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A164F3F16E7317A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a164f3f16e7317a5(regime);
                    bencher.iter(|| reference_a164f3f16e7317a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BBAA4FD790B7A6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bbaa4fd790b7a6b(regime);
                    bencher.iter(|| rust_6bbaa4fd790b7a6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BBAA4FD790B7A6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bbaa4fd790b7a6b(regime);
                    bencher.iter(|| reference_6bbaa4fd790b7a6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45142FB0C20AD9BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45142fb0c20ad9bb(regime);
                    bencher.iter(|| rust_45142fb0c20ad9bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45142FB0C20AD9BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45142fb0c20ad9bb(regime);
                    bencher.iter(|| reference_45142fb0c20ad9bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1F53E1121C9F353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1f53e1121c9f353(regime);
                    bencher.iter(|| rust_d1f53e1121c9f353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1F53E1121C9F353.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1f53e1121c9f353(regime);
                    bencher.iter(|| reference_d1f53e1121c9f353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21236A3F1147178E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21236a3f1147178e(regime);
                    bencher.iter(|| rust_21236a3f1147178e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21236A3F1147178E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21236a3f1147178e(regime);
                    bencher.iter(|| reference_21236a3f1147178e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E30945D8A058B29B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e30945d8a058b29b(regime);
                    bencher.iter(|| rust_e30945d8a058b29b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E30945D8A058B29B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e30945d8a058b29b(regime);
                    bencher.iter(|| reference_e30945d8a058b29b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_275C87A9FD3E05C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_275c87a9fd3e05c5(regime);
                    bencher.iter(|| rust_275c87a9fd3e05c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_275C87A9FD3E05C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_275c87a9fd3e05c5(regime);
                    bencher.iter(|| reference_275c87a9fd3e05c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CAFFB996A348CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1caffb996a348cd5(regime);
                    bencher.iter(|| rust_1caffb996a348cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CAFFB996A348CD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1caffb996a348cd5(regime);
                    bencher.iter(|| reference_1caffb996a348cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A8778F46FB62CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a8778f46fb62cdb(regime);
                    bencher.iter(|| rust_2a8778f46fb62cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A8778F46FB62CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a8778f46fb62cdb(regime);
                    bencher.iter(|| reference_2a8778f46fb62cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CC8731CDD3153BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cc8731cdd3153bf(regime);
                    bencher.iter(|| rust_4cc8731cdd3153bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CC8731CDD3153BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cc8731cdd3153bf(regime);
                    bencher.iter(|| reference_4cc8731cdd3153bf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F8DA051AFCC4201B , REFERENCE_F8DA051AFCC4201B , RUST_FF6CD05E1A473C90 , REFERENCE_FF6CD05E1A473C90 , RUST_68AEA9BE97DDE06B , REFERENCE_68AEA9BE97DDE06B , RUST_91A00965B16008B6 , REFERENCE_91A00965B16008B6 , RUST_E649463988E63246 , REFERENCE_E649463988E63246 , RUST_BDFB57B7385B4F9B , REFERENCE_BDFB57B7385B4F9B , RUST_EBD5F3B9430B02FB , REFERENCE_EBD5F3B9430B02FB , RUST_2CCAE9FB34C007DE , REFERENCE_2CCAE9FB34C007DE , RUST_28899E29E10C0186 , REFERENCE_28899E29E10C0186 , RUST_81A1B12F61B384D1 , REFERENCE_81A1B12F61B384D1 , RUST_B5F82D15C61528E6 , REFERENCE_B5F82D15C61528E6 , RUST_625DBCB8AB58CF88 , REFERENCE_625DBCB8AB58CF88 , RUST_78D68A593AB1ED11 , REFERENCE_78D68A593AB1ED11 , RUST_05FA8675F599F39F , REFERENCE_05FA8675F599F39F , RUST_162C8F66BC240893 , REFERENCE_162C8F66BC240893 , RUST_1FBCFAEDAFEECAE6 , REFERENCE_1FBCFAEDAFEECAE6 , RUST_2DADFBFAE8CEF27B , REFERENCE_2DADFBFAE8CEF27B , RUST_5592E57AD7AEDD76 , REFERENCE_5592E57AD7AEDD76 , RUST_60F346FE91F9DAFC , REFERENCE_60F346FE91F9DAFC , RUST_6C6ADC3C28366C5D , REFERENCE_6C6ADC3C28366C5D , RUST_78C1D4E5B6EEF610 , REFERENCE_78C1D4E5B6EEF610 , RUST_8C0A70F91F7CFFB0 , REFERENCE_8C0A70F91F7CFFB0 , RUST_A164F3F16E7317A5 , REFERENCE_A164F3F16E7317A5 , RUST_6BBAA4FD790B7A6B , REFERENCE_6BBAA4FD790B7A6B , RUST_45142FB0C20AD9BB , REFERENCE_45142FB0C20AD9BB , RUST_D1F53E1121C9F353 , REFERENCE_D1F53E1121C9F353 , RUST_21236A3F1147178E , REFERENCE_21236A3F1147178E , RUST_E30945D8A058B29B , REFERENCE_E30945D8A058B29B , RUST_275C87A9FD3E05C5 , REFERENCE_275C87A9FD3E05C5 , RUST_1CAFFB996A348CD5 , REFERENCE_1CAFFB996A348CD5 , RUST_2A8778F46FB62CDB , REFERENCE_2A8778F46FB62CDB , RUST_4CC8731CDD3153BF , REFERENCE_4CC8731CDD3153BF] , } , } ,);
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
