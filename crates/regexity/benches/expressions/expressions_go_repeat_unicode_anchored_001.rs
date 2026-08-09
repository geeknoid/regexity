//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_001";
regexity::regex!(Native0, "^([-.\\w]+)\\s*=\\s*", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([-.\\w]+)\\s*=\\s*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(\\d+)%?$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(\\d+)%?$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([\\w-]+)\\s([\\S]+)$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([\\w-]+)\\s([\\S]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([\\w-]+)\\s[{]{1}$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([\\w-]+)\\s[{]{1}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([\\w\\s]+):([\\s\\w]+)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([\\w\\s]+):([\\s\\w]+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(\\w+)_via_(\\w+)$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(\\w+)_via_(\\w+)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d+)-(\\d+)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d+)-(\\d+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([\\w-]+)/([\\w-]+)$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([\\w-]+)/([\\w-]+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\d+)x(\\d+)(t|b|f)?$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\d+)x(\\d+)(t|b|f)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^([-.\\w]+)/([-.\\w]+)/([^@]+\\.ya?ml)@(.+)$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^([-.\\w]+)/([-.\\w]+)/([^@]+\\.ya?ml)@(.+)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(?:([^/]+)/([^/]+))#(\\d+)$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(?:([^/]+)/([^/]+))#(\\d+)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^([\\d.]+)\\+git(\\d+)\\.", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([\\d.]+)\\+git(\\d+)\\.", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(\\w+)\\((\\w+)\\)$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(\\w+)\\((\\w+)\\)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^([^/]+)/(.*)/([^/]+)$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^([^/]+)/(.*)/([^/]+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^([^ ]+) [ *](.+)$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^([^ ]+) [ *](.+)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^([^:]+):\\s+(.+)$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^([^:]+):\\s+(.+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.+)/\\d+$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.+)/\\d+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(.+)\\.v\\d+\\.xml$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(.+)\\.v\\d+\\.xml$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(\\S+)\\-[a-z0-9]{9,10}\\-[a-z0-9]{5}$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(\\S+)\\-[a-z0-9]{9,10}\\-[a-z0-9]{5}$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(\\d{2})(\\d{2})(\\d{2})$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\d{2})(\\d{2})(\\d{2})$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.*?)\\s*\\(.*\\)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.*?)\\s*\\(.*\\)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(.*?)/([^/]+)/?$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(.*?)/([^/]+)/?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.*)([hms])$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.*)([hms])$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.*)\\(U\\+([0-9A-Fa-f]+)\\)$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.*)\\(U\\+([0-9A-Fa-f]+)\\)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(.*)/dav/files/([^/]+)", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(.*)/dav/files/([^/]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(.*)-(\\d{5})-of-(\\d{5})\\.gguf$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(.*)-(\\d{5})-of-(\\d{5})\\.gguf$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(.*)/keys/([^/]*)$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(.*)/keys/([^/]*)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(\\S*) (\\S*)$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(\\S*) (\\S*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?P<name>[^|]*)\\|(?P<description>[^|]*)\\|(?P<status_code>.*)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?P<name>[^|]*)\\|(?P<description>[^|]*)\\|(?P<status_code>.*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(.*) \\[(.*)\\.test\\]", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(.*) \\[(.*)\\.test\\]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(.*)/v\\d+$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(.*)/v\\d+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(\\S) +(-?\\d+) (\\S+) (\\S+) (\\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\d\\.\\d{9}[+-]\\d{4}) (\".+\")$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(\\S) +(-?\\d+) (\\S+) (\\S+) (\\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\d\\.\\d{9}[+-]\\d{4}) (\".+\")$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16537usize,
        id: "afe2690293ef3ae2",
        pattern: "^([-.\\w]+)\\s*=\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/binwiederhier/ntfy/blob/10cb6506f836dbb00bb77e3b52669f6ace37f555/action/action.go#L34",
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
        index: 9953usize,
        id: "706c320bf73b6bc9",
        pattern: "^(\\d+)%?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/job_restart.go",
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
        index: 9741usize,
        id: "fd57060d1a7f7e63",
        pattern: "^([\\w-]+)\\s([\\S]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 9742usize,
        id: "419b3942fa09e7be",
        pattern: "^([\\w-]+)\\s[{]{1}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 9752usize,
        id: "3b351cee1a4fe6f9",
        pattern: "^([\\w\\s]+):([\\s\\w]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 10084usize,
        id: "2cbd1c587843f209",
        pattern: "^(\\w+)_via_(\\w+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/record_field_resolver_runner.go",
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
        index: 9964usize,
        id: "ec9bfaded98a4002",
        pattern: "^(\\d+)-(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/lib/idset/idset.go",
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
        index: 9736usize,
        id: "f3e31dcd6e0aa6ce",
        pattern: "^([\\w-]+)/([\\w-]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/bin/get-github-release.go",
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
        index: 9982usize,
        id: "aac32e87f91b5dc5",
        pattern: "^(\\d+)x(\\d+)(t|b|f)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/filesystem/filesystem.go",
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
        index: 9636usize,
        id: "96a7dc0b2afe9feb",
        pattern: "^([-.\\w]+)/([-.\\w]+)/([^@]+\\.ya?ml)@(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/actions/jobparser/uses.go",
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
        index: 9036usize,
        id: "4d8ab1860839a19d",
        pattern: "^(?:([^/]+)/([^/]+))#(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/shared/finder.go",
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
        index: 15928usize,
        id: "f1dc1d9ea4bd4dda",
        pattern: "^([\\d.]+)\\+git(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Duncan-Ireri/nexus-shell/blob/33e037d9118aefafc8d0a9d48b53090713b442c1/core/cmd/nexus/commands_common.go#L221",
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
        index: 10080usize,
        id: "9c499e48fb533fe4",
        pattern: "^(\\w+)\\((\\w+)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/record_query_expand.go",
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
        index: 16097usize,
        id: "a82fa0d77baf5bee",
        pattern: "^([^/]+)/(.*)/([^/]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes-csi/csi-driver-nfs/blob/994ba58c4964de5aa2df7bef13541a921cb7df19/pkg/nfs/controllerserver.go#L952",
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
        index: 9759usize,
        id: "01b73c43d8823af5",
        pattern: "^([^ ]+) [ *](.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/operations/check.go",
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
        index: 9790usize,
        id: "20cf7b2efe73ccfb",
        pattern: "^([^:]+):\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 8911usize,
        id: "53a2fe7521c2199f",
        pattern: "^(.+)/\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/config/kv/kv_node.go",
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
        index: 16376usize,
        id: "c3355555930fce2f",
        pattern: "^(.+)\\.v\\d+\\.xml$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kmoneil/jr/blob/92017cfb13d67cf5fdf5b74e0ea8af5ef9f9b2c6/internal/lint/goldens_test.go#L116",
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
        index: 15796usize,
        id: "093d8b0aff06ab0b",
        pattern: "^(\\S+)\\-[a-z0-9]{9,10}\\-[a-z0-9]{5}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/skupperproject/skupper/blob/06223ca4030444a2c7b273fa19d8decb1c9e3f87/internal/kube/controller/controller.go#L204",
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
        index: 16237usize,
        id: "a4ca4004868de3d2",
        pattern: "^(\\d{2})(\\d{2})(\\d{2})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/adamf/jetway/blob/133df0ddb25142462832331f70cf9020e40ec59d/pkg/typeb/typeb.go#L164",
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
        index: 8894usize,
        id: "7f718d2a0d2c4bb5",
        pattern: "^(.*?)\\s*\\(.*\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/tools/optimize-test-sharding/main.go",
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
        index: 8885usize,
        id: "2bdcb54dba415669",
        pattern: "^(.*?)/([^/]+)/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/prune-junit-xml/prunexml.go",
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
        index: 8843usize,
        id: "b67f5c4610b448c9",
        pattern: "^(.*)([hms])$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 16643usize,
        id: "2269d6865629ab3d",
        pattern: "^(.*)\\(U\\+([0-9A-Fa-f]+)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L153",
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
        index: 8849usize,
        id: "3afdcfa4a19a1b00",
        pattern: "^(.*)/dav/files/([^/]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/webdav/webdav.go",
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
        index: 15724usize,
        id: "dcd33428001a343b",
        pattern: "^(.*)-(\\d{5})-of-(\\d{5})\\.gguf$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/server/create.go#L1109",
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
        index: 8850usize,
        id: "929be4c0e8441024",
        pattern: "^(.*)/keys/([^/]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/command/transit_import_key.go",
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
        index: 16023usize,
        id: "b2eef9a5c3b7503d",
        pattern: "^(\\S*) (\\S*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L74",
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
        index: 9489usize,
        id: "fde89b5d8f64b496",
        pattern: "^(?P<name>[^|]*)\\|(?P<description>[^|]*)\\|(?P<status_code>.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ipmi_sensor/ipmi_sensor.go",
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
        index: 8840usize,
        id: "26ba508433cc0da1",
        pattern: "^(.*) \\[(.*)\\.test\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/lint/package.go",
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
        index: 8852usize,
        id: "b3b3a2a4261aa8cc",
        pattern: "^(.*)/v\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/cmd/tools/getproto/main.go",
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
        index: 9911usize,
        id: "1c9e9e249dac3a08",
        pattern: "^(\\S) +(-?\\d+) (\\S+) (\\S+) (\\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\d\\.\\d{9}[+-]\\d{4}) (\".+\")$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/bisync/listing.go",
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
    fn setup_rust_afe2690293ef3ae2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AFE2690293EF3AE2, GROUP_NAME, "count_rust_w_s_s_afe2690293ef3ae2")]
    #[bench::empty(args = (0usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afe2690293ef3ae2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afe2690293ef3ae2)]
    fn rust_afe2690293ef3ae2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afe2690293ef3ae2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afe2690293ef3ae2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFE2690293EF3AE2,
        GROUP_NAME,
        "count_rust_w_s_s_afe2690293ef3ae2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afe2690293ef3ae2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afe2690293ef3ae2)]
    fn reference_afe2690293ef3ae2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afe2690293ef3ae2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_706c320bf73b6bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_706C320BF73B6BC9, GROUP_NAME, "count_rust_d_706c320bf73b6bc9")]
    #[bench::empty(args = (0usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_706c320bf73b6bc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_706c320bf73b6bc9)]
    fn rust_706c320bf73b6bc9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_706c320bf73b6bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_706c320bf73b6bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_706C320BF73B6BC9,
        GROUP_NAME,
        "count_rust_d_706c320bf73b6bc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_706c320bf73b6bc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_706c320bf73b6bc9)]
    fn reference_706c320bf73b6bc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_706c320bf73b6bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd57060d1a7f7e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FD57060D1A7F7E63, GROUP_NAME, "count_rust_w_s_s_fd57060d1a7f7e63")]
    #[bench::empty(args = (0usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd57060d1a7f7e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd57060d1a7f7e63)]
    fn rust_fd57060d1a7f7e63(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd57060d1a7f7e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd57060d1a7f7e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD57060D1A7F7E63,
        GROUP_NAME,
        "count_rust_w_s_s_fd57060d1a7f7e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd57060d1a7f7e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd57060d1a7f7e63)]
    fn reference_fd57060d1a7f7e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd57060d1a7f7e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_419b3942fa09e7be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_419B3942FA09E7BE, GROUP_NAME, "count_rust_w_s_1_419b3942fa09e7be")]
    #[bench::empty(args = (0usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_419b3942fa09e7be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_419b3942fa09e7be)]
    fn rust_419b3942fa09e7be(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_419b3942fa09e7be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_419b3942fa09e7be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_419B3942FA09E7BE,
        GROUP_NAME,
        "count_rust_w_s_1_419b3942fa09e7be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_419b3942fa09e7be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_419b3942fa09e7be)]
    fn reference_419b3942fa09e7be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_419b3942fa09e7be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b351cee1a4fe6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B351CEE1A4FE6F9,
        GROUP_NAME,
        "count_rust_w_s_s_w_3b351cee1a4fe6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b351cee1a4fe6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b351cee1a4fe6f9)]
    fn rust_3b351cee1a4fe6f9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b351cee1a4fe6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b351cee1a4fe6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B351CEE1A4FE6F9,
        GROUP_NAME,
        "count_rust_w_s_s_w_3b351cee1a4fe6f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b351cee1a4fe6f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b351cee1a4fe6f9)]
    fn reference_3b351cee1a4fe6f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b351cee1a4fe6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cbd1c587843f209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CBD1C587843F209,
        GROUP_NAME,
        "count_rust_w_via_w_2cbd1c587843f209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cbd1c587843f209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cbd1c587843f209)]
    fn rust_2cbd1c587843f209(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cbd1c587843f209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cbd1c587843f209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CBD1C587843F209,
        GROUP_NAME,
        "count_rust_w_via_w_2cbd1c587843f209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cbd1c587843f209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cbd1c587843f209)]
    fn reference_2cbd1c587843f209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cbd1c587843f209"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec9bfaded98a4002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC9BFADED98A4002, GROUP_NAME, "count_rust_d_d_ec9bfaded98a4002")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9bfaded98a4002)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9bfaded98a4002)]
    fn rust_ec9bfaded98a4002(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9bfaded98a4002"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9bfaded98a4002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9BFADED98A4002,
        GROUP_NAME,
        "count_rust_d_d_ec9bfaded98a4002"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9bfaded98a4002)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9bfaded98a4002)]
    fn reference_ec9bfaded98a4002(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9bfaded98a4002"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3e31dcd6e0aa6ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3E31DCD6E0AA6CE, GROUP_NAME, "count_rust_w_w_f3e31dcd6e0aa6ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3e31dcd6e0aa6ce)]
    fn rust_f3e31dcd6e0aa6ce(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3e31dcd6e0aa6ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3e31dcd6e0aa6ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3E31DCD6E0AA6CE,
        GROUP_NAME,
        "count_rust_w_w_f3e31dcd6e0aa6ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3e31dcd6e0aa6ce)]
    fn reference_f3e31dcd6e0aa6ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3e31dcd6e0aa6ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aac32e87f91b5dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAC32E87F91B5DC5,
        GROUP_NAME,
        "count_rust_d_x_d_t_aac32e87f91b5dc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aac32e87f91b5dc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aac32e87f91b5dc5)]
    fn rust_aac32e87f91b5dc5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aac32e87f91b5dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aac32e87f91b5dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAC32E87F91B5DC5,
        GROUP_NAME,
        "count_rust_d_x_d_t_aac32e87f91b5dc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aac32e87f91b5dc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aac32e87f91b5dc5)]
    fn reference_aac32e87f91b5dc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aac32e87f91b5dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96a7dc0b2afe9feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96A7DC0B2AFE9FEB,
        GROUP_NAME,
        "count_rust_w_w_ya_ml_96a7dc0b2afe9feb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96a7dc0b2afe9feb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96a7dc0b2afe9feb)]
    fn rust_96a7dc0b2afe9feb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96a7dc0b2afe9feb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96a7dc0b2afe9feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96A7DC0B2AFE9FEB,
        GROUP_NAME,
        "count_rust_w_w_ya_ml_96a7dc0b2afe9feb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96a7dc0b2afe9feb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96a7dc0b2afe9feb)]
    fn reference_96a7dc0b2afe9feb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96a7dc0b2afe9feb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d8ab1860839a19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D8AB1860839A19D, GROUP_NAME, "count_rust_d_4d8ab1860839a19d")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d8ab1860839a19d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d8ab1860839a19d)]
    fn rust_4d8ab1860839a19d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d8ab1860839a19d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d8ab1860839a19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D8AB1860839A19D,
        GROUP_NAME,
        "count_rust_d_4d8ab1860839a19d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d8ab1860839a19d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d8ab1860839a19d)]
    fn reference_4d8ab1860839a19d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d8ab1860839a19d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1dc1d9ea4bd4dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1DC1D9EA4BD4DDA,
        GROUP_NAME,
        "count_rust_d_git_d_f1dc1d9ea4bd4dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1dc1d9ea4bd4dda)]
    fn rust_f1dc1d9ea4bd4dda(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1dc1d9ea4bd4dda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1dc1d9ea4bd4dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1DC1D9EA4BD4DDA,
        GROUP_NAME,
        "count_rust_d_git_d_f1dc1d9ea4bd4dda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1dc1d9ea4bd4dda)]
    fn reference_f1dc1d9ea4bd4dda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1dc1d9ea4bd4dda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c499e48fb533fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9C499E48FB533FE4, GROUP_NAME, "count_rust_w_w_9c499e48fb533fe4")]
    #[bench::empty(args = (0usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c499e48fb533fe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c499e48fb533fe4)]
    fn rust_9c499e48fb533fe4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c499e48fb533fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c499e48fb533fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C499E48FB533FE4,
        GROUP_NAME,
        "count_rust_w_w_9c499e48fb533fe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c499e48fb533fe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c499e48fb533fe4)]
    fn reference_9c499e48fb533fe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c499e48fb533fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82fa0d77baf5bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82FA0D77BAF5BEE,
        GROUP_NAME,
        "count_rust_pattern_a82fa0d77baf5bee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82fa0d77baf5bee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82fa0d77baf5bee)]
    fn rust_a82fa0d77baf5bee(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82fa0d77baf5bee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82fa0d77baf5bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82FA0D77BAF5BEE,
        GROUP_NAME,
        "count_rust_pattern_a82fa0d77baf5bee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82fa0d77baf5bee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82fa0d77baf5bee)]
    fn reference_a82fa0d77baf5bee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82fa0d77baf5bee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01b73c43d8823af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01B73C43D8823AF5,
        GROUP_NAME,
        "count_rust_pattern_01b73c43d8823af5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01b73c43d8823af5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01b73c43d8823af5)]
    fn rust_01b73c43d8823af5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01b73c43d8823af5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01b73c43d8823af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01B73C43D8823AF5,
        GROUP_NAME,
        "count_rust_pattern_01b73c43d8823af5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01b73c43d8823af5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01b73c43d8823af5)]
    fn reference_01b73c43d8823af5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01b73c43d8823af5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20cf7b2efe73ccfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20CF7B2EFE73CCFB, GROUP_NAME, "count_rust_s_20cf7b2efe73ccfb")]
    #[bench::empty(args = (0usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20cf7b2efe73ccfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20cf7b2efe73ccfb)]
    fn rust_20cf7b2efe73ccfb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20cf7b2efe73ccfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20cf7b2efe73ccfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20CF7B2EFE73CCFB,
        GROUP_NAME,
        "count_rust_s_20cf7b2efe73ccfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20cf7b2efe73ccfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20cf7b2efe73ccfb)]
    fn reference_20cf7b2efe73ccfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20cf7b2efe73ccfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53a2fe7521c2199f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_53A2FE7521C2199F, GROUP_NAME, "count_rust_d_53a2fe7521c2199f")]
    #[bench::empty(args = (0usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53a2fe7521c2199f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53a2fe7521c2199f)]
    fn rust_53a2fe7521c2199f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53a2fe7521c2199f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53a2fe7521c2199f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53A2FE7521C2199F,
        GROUP_NAME,
        "count_rust_d_53a2fe7521c2199f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53a2fe7521c2199f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53a2fe7521c2199f)]
    fn reference_53a2fe7521c2199f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53a2fe7521c2199f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3355555930fce2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3355555930FCE2F,
        GROUP_NAME,
        "count_rust_v_d_xml_c3355555930fce2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3355555930fce2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3355555930fce2f)]
    fn rust_c3355555930fce2f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3355555930fce2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3355555930fce2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3355555930FCE2F,
        GROUP_NAME,
        "count_rust_v_d_xml_c3355555930fce2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3355555930fce2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3355555930fce2f)]
    fn reference_c3355555930fce2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3355555930fce2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_093d8b0aff06ab0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_093D8B0AFF06AB0B,
        GROUP_NAME,
        "count_rust_s_a_z0_9_093d8b0aff06ab0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_093d8b0aff06ab0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_093d8b0aff06ab0b)]
    fn rust_093d8b0aff06ab0b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_093d8b0aff06ab0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_093d8b0aff06ab0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_093D8B0AFF06AB0B,
        GROUP_NAME,
        "count_rust_s_a_z0_9_093d8b0aff06ab0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_093d8b0aff06ab0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_093d8b0aff06ab0b)]
    fn reference_093d8b0aff06ab0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_093d8b0aff06ab0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4ca4004868de3d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4CA4004868DE3D2,
        GROUP_NAME,
        "count_rust_d_2_d_2_a4ca4004868de3d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4ca4004868de3d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4ca4004868de3d2)]
    fn rust_a4ca4004868de3d2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4ca4004868de3d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4ca4004868de3d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4CA4004868DE3D2,
        GROUP_NAME,
        "count_rust_d_2_d_2_a4ca4004868de3d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4ca4004868de3d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4ca4004868de3d2)]
    fn reference_a4ca4004868de3d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4ca4004868de3d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f718d2a0d2c4bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F718D2A0D2C4BB5, GROUP_NAME, "count_rust_s_7f718d2a0d2c4bb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f718d2a0d2c4bb5)]
    fn rust_7f718d2a0d2c4bb5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f718d2a0d2c4bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f718d2a0d2c4bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F718D2A0D2C4BB5,
        GROUP_NAME,
        "count_rust_s_7f718d2a0d2c4bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f718d2a0d2c4bb5)]
    fn reference_7f718d2a0d2c4bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f718d2a0d2c4bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bdcb54dba415669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BDCB54DBA415669,
        GROUP_NAME,
        "count_rust_pattern_2bdcb54dba415669"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bdcb54dba415669)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bdcb54dba415669)]
    fn rust_2bdcb54dba415669(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bdcb54dba415669"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bdcb54dba415669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BDCB54DBA415669,
        GROUP_NAME,
        "count_rust_pattern_2bdcb54dba415669"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bdcb54dba415669)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bdcb54dba415669)]
    fn reference_2bdcb54dba415669(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bdcb54dba415669"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b67f5c4610b448c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B67F5C4610B448C9, GROUP_NAME, "count_rust_hms_b67f5c4610b448c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b67f5c4610b448c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b67f5c4610b448c9)]
    fn rust_b67f5c4610b448c9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b67f5c4610b448c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b67f5c4610b448c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B67F5C4610B448C9,
        GROUP_NAME,
        "count_rust_hms_b67f5c4610b448c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b67f5c4610b448c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b67f5c4610b448c9)]
    fn reference_b67f5c4610b448c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b67f5c4610b448c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2269d6865629ab3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2269D6865629AB3D,
        GROUP_NAME,
        "count_rust_u_0_9a_fa_2269d6865629ab3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2269d6865629ab3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2269d6865629ab3d)]
    fn rust_2269d6865629ab3d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2269d6865629ab3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2269d6865629ab3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2269D6865629AB3D,
        GROUP_NAME,
        "count_rust_u_0_9a_fa_2269d6865629ab3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2269d6865629ab3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2269d6865629ab3d)]
    fn reference_2269d6865629ab3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2269d6865629ab3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3afdcfa4a19a1b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AFDCFA4A19A1B00,
        GROUP_NAME,
        "count_rust_dav_files_3afdcfa4a19a1b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3afdcfa4a19a1b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3afdcfa4a19a1b00)]
    fn rust_3afdcfa4a19a1b00(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3afdcfa4a19a1b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3afdcfa4a19a1b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AFDCFA4A19A1B00,
        GROUP_NAME,
        "count_rust_dav_files_3afdcfa4a19a1b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3afdcfa4a19a1b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3afdcfa4a19a1b00)]
    fn reference_3afdcfa4a19a1b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3afdcfa4a19a1b00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd33428001a343b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD33428001A343B,
        GROUP_NAME,
        "count_rust_d_5_of_d_dcd33428001a343b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd33428001a343b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd33428001a343b)]
    fn rust_dcd33428001a343b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd33428001a343b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd33428001a343b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD33428001A343B,
        GROUP_NAME,
        "count_rust_d_5_of_d_dcd33428001a343b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd33428001a343b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd33428001a343b)]
    fn reference_dcd33428001a343b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd33428001a343b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_929be4c0e8441024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_929BE4C0E8441024, GROUP_NAME, "count_rust_keys_929be4c0e8441024")]
    #[bench::empty(args = (0usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::space_run(args = (8usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::alternating(args = (10usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_929be4c0e8441024)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_929be4c0e8441024)]
    fn rust_929be4c0e8441024(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_929be4c0e8441024"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_929be4c0e8441024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_929BE4C0E8441024,
        GROUP_NAME,
        "count_rust_keys_929be4c0e8441024"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_929be4c0e8441024)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_929be4c0e8441024)]
    fn reference_929be4c0e8441024(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_929be4c0e8441024"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2eef9a5c3b7503d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B2EEF9A5C3B7503D, GROUP_NAME, "count_rust_s_s_b2eef9a5c3b7503d")]
    #[bench::empty(args = (0usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2eef9a5c3b7503d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2eef9a5c3b7503d)]
    fn rust_b2eef9a5c3b7503d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2eef9a5c3b7503d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2eef9a5c3b7503d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2EEF9A5C3B7503D,
        GROUP_NAME,
        "count_rust_s_s_b2eef9a5c3b7503d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2eef9a5c3b7503d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2eef9a5c3b7503d)]
    fn reference_b2eef9a5c3b7503d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2eef9a5c3b7503d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fde89b5d8f64b496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDE89B5D8F64B496,
        GROUP_NAME,
        "count_rust_p_name_p_description_fde89b5d8f64b496"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fde89b5d8f64b496)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fde89b5d8f64b496)]
    fn rust_fde89b5d8f64b496(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fde89b5d8f64b496"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fde89b5d8f64b496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDE89B5D8F64B496,
        GROUP_NAME,
        "count_rust_p_name_p_description_fde89b5d8f64b496"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fde89b5d8f64b496)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fde89b5d8f64b496)]
    fn reference_fde89b5d8f64b496(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fde89b5d8f64b496"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26ba508433cc0da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26BA508433CC0DA1, GROUP_NAME, "count_rust_test_26ba508433cc0da1")]
    #[bench::empty(args = (0usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26ba508433cc0da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26ba508433cc0da1)]
    fn rust_26ba508433cc0da1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26ba508433cc0da1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26ba508433cc0da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26BA508433CC0DA1,
        GROUP_NAME,
        "count_rust_test_26ba508433cc0da1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26ba508433cc0da1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26ba508433cc0da1)]
    fn reference_26ba508433cc0da1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26ba508433cc0da1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3b3a2a4261aa8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B3B3A2A4261AA8CC, GROUP_NAME, "count_rust_v_d_b3b3a2a4261aa8cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3b3a2a4261aa8cc)]
    fn rust_b3b3a2a4261aa8cc(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3b3a2a4261aa8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3b3a2a4261aa8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3B3A2A4261AA8CC,
        GROUP_NAME,
        "count_rust_v_d_b3b3a2a4261aa8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3b3a2a4261aa8cc)]
    fn reference_b3b3a2a4261aa8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3b3a2a4261aa8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c9e9e249dac3a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C9E9E249DAC3A08,
        GROUP_NAME,
        "count_rust_s_d_s_s_1c9e9e249dac3a08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c9e9e249dac3a08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c9e9e249dac3a08)]
    fn rust_1c9e9e249dac3a08(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c9e9e249dac3a08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c9e9e249dac3a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C9E9E249DAC3A08,
        GROUP_NAME,
        "count_rust_s_d_s_s_1c9e9e249dac3a08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c9e9e249dac3a08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c9e9e249dac3a08)]
    fn reference_1c9e9e249dac3a08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c9e9e249dac3a08"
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
                criterion::BenchmarkId::new(RUST_AFE2690293EF3AE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afe2690293ef3ae2(regime);
                    bencher.iter(|| rust_afe2690293ef3ae2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFE2690293EF3AE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afe2690293ef3ae2(regime);
                    bencher.iter(|| reference_afe2690293ef3ae2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_706C320BF73B6BC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_706c320bf73b6bc9(regime);
                    bencher.iter(|| rust_706c320bf73b6bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_706C320BF73B6BC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_706c320bf73b6bc9(regime);
                    bencher.iter(|| reference_706c320bf73b6bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD57060D1A7F7E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd57060d1a7f7e63(regime);
                    bencher.iter(|| rust_fd57060d1a7f7e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD57060D1A7F7E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd57060d1a7f7e63(regime);
                    bencher.iter(|| reference_fd57060d1a7f7e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_419B3942FA09E7BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_419b3942fa09e7be(regime);
                    bencher.iter(|| rust_419b3942fa09e7be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_419B3942FA09E7BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_419b3942fa09e7be(regime);
                    bencher.iter(|| reference_419b3942fa09e7be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B351CEE1A4FE6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b351cee1a4fe6f9(regime);
                    bencher.iter(|| rust_3b351cee1a4fe6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B351CEE1A4FE6F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b351cee1a4fe6f9(regime);
                    bencher.iter(|| reference_3b351cee1a4fe6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CBD1C587843F209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cbd1c587843f209(regime);
                    bencher.iter(|| rust_2cbd1c587843f209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CBD1C587843F209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cbd1c587843f209(regime);
                    bencher.iter(|| reference_2cbd1c587843f209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC9BFADED98A4002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9bfaded98a4002(regime);
                    bencher.iter(|| rust_ec9bfaded98a4002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9BFADED98A4002.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9bfaded98a4002(regime);
                    bencher.iter(|| reference_ec9bfaded98a4002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3E31DCD6E0AA6CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3e31dcd6e0aa6ce(regime);
                    bencher.iter(|| rust_f3e31dcd6e0aa6ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3E31DCD6E0AA6CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3e31dcd6e0aa6ce(regime);
                    bencher.iter(|| reference_f3e31dcd6e0aa6ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAC32E87F91B5DC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aac32e87f91b5dc5(regime);
                    bencher.iter(|| rust_aac32e87f91b5dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAC32E87F91B5DC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aac32e87f91b5dc5(regime);
                    bencher.iter(|| reference_aac32e87f91b5dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96A7DC0B2AFE9FEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96a7dc0b2afe9feb(regime);
                    bencher.iter(|| rust_96a7dc0b2afe9feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96A7DC0B2AFE9FEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96a7dc0b2afe9feb(regime);
                    bencher.iter(|| reference_96a7dc0b2afe9feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D8AB1860839A19D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d8ab1860839a19d(regime);
                    bencher.iter(|| rust_4d8ab1860839a19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D8AB1860839A19D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d8ab1860839a19d(regime);
                    bencher.iter(|| reference_4d8ab1860839a19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1DC1D9EA4BD4DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1dc1d9ea4bd4dda(regime);
                    bencher.iter(|| rust_f1dc1d9ea4bd4dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1DC1D9EA4BD4DDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1dc1d9ea4bd4dda(regime);
                    bencher.iter(|| reference_f1dc1d9ea4bd4dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C499E48FB533FE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c499e48fb533fe4(regime);
                    bencher.iter(|| rust_9c499e48fb533fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C499E48FB533FE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c499e48fb533fe4(regime);
                    bencher.iter(|| reference_9c499e48fb533fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82FA0D77BAF5BEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82fa0d77baf5bee(regime);
                    bencher.iter(|| rust_a82fa0d77baf5bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82FA0D77BAF5BEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82fa0d77baf5bee(regime);
                    bencher.iter(|| reference_a82fa0d77baf5bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01B73C43D8823AF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01b73c43d8823af5(regime);
                    bencher.iter(|| rust_01b73c43d8823af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01B73C43D8823AF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01b73c43d8823af5(regime);
                    bencher.iter(|| reference_01b73c43d8823af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20CF7B2EFE73CCFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20cf7b2efe73ccfb(regime);
                    bencher.iter(|| rust_20cf7b2efe73ccfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20CF7B2EFE73CCFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20cf7b2efe73ccfb(regime);
                    bencher.iter(|| reference_20cf7b2efe73ccfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53A2FE7521C2199F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53a2fe7521c2199f(regime);
                    bencher.iter(|| rust_53a2fe7521c2199f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53A2FE7521C2199F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53a2fe7521c2199f(regime);
                    bencher.iter(|| reference_53a2fe7521c2199f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3355555930FCE2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3355555930fce2f(regime);
                    bencher.iter(|| rust_c3355555930fce2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3355555930FCE2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3355555930fce2f(regime);
                    bencher.iter(|| reference_c3355555930fce2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_093D8B0AFF06AB0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_093d8b0aff06ab0b(regime);
                    bencher.iter(|| rust_093d8b0aff06ab0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_093D8B0AFF06AB0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_093d8b0aff06ab0b(regime);
                    bencher.iter(|| reference_093d8b0aff06ab0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4CA4004868DE3D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4ca4004868de3d2(regime);
                    bencher.iter(|| rust_a4ca4004868de3d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4CA4004868DE3D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4ca4004868de3d2(regime);
                    bencher.iter(|| reference_a4ca4004868de3d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F718D2A0D2C4BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f718d2a0d2c4bb5(regime);
                    bencher.iter(|| rust_7f718d2a0d2c4bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F718D2A0D2C4BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f718d2a0d2c4bb5(regime);
                    bencher.iter(|| reference_7f718d2a0d2c4bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BDCB54DBA415669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bdcb54dba415669(regime);
                    bencher.iter(|| rust_2bdcb54dba415669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BDCB54DBA415669.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bdcb54dba415669(regime);
                    bencher.iter(|| reference_2bdcb54dba415669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B67F5C4610B448C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b67f5c4610b448c9(regime);
                    bencher.iter(|| rust_b67f5c4610b448c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B67F5C4610B448C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b67f5c4610b448c9(regime);
                    bencher.iter(|| reference_b67f5c4610b448c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2269D6865629AB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2269d6865629ab3d(regime);
                    bencher.iter(|| rust_2269d6865629ab3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2269D6865629AB3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2269d6865629ab3d(regime);
                    bencher.iter(|| reference_2269d6865629ab3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AFDCFA4A19A1B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3afdcfa4a19a1b00(regime);
                    bencher.iter(|| rust_3afdcfa4a19a1b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AFDCFA4A19A1B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3afdcfa4a19a1b00(regime);
                    bencher.iter(|| reference_3afdcfa4a19a1b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD33428001A343B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd33428001a343b(regime);
                    bencher.iter(|| rust_dcd33428001a343b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD33428001A343B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd33428001a343b(regime);
                    bencher.iter(|| reference_dcd33428001a343b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_929BE4C0E8441024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_929be4c0e8441024(regime);
                    bencher.iter(|| rust_929be4c0e8441024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_929BE4C0E8441024.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_929be4c0e8441024(regime);
                    bencher.iter(|| reference_929be4c0e8441024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2EEF9A5C3B7503D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2eef9a5c3b7503d(regime);
                    bencher.iter(|| rust_b2eef9a5c3b7503d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2EEF9A5C3B7503D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2eef9a5c3b7503d(regime);
                    bencher.iter(|| reference_b2eef9a5c3b7503d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDE89B5D8F64B496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fde89b5d8f64b496(regime);
                    bencher.iter(|| rust_fde89b5d8f64b496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDE89B5D8F64B496.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fde89b5d8f64b496(regime);
                    bencher.iter(|| reference_fde89b5d8f64b496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26BA508433CC0DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26ba508433cc0da1(regime);
                    bencher.iter(|| rust_26ba508433cc0da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26BA508433CC0DA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26ba508433cc0da1(regime);
                    bencher.iter(|| reference_26ba508433cc0da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3B3A2A4261AA8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3b3a2a4261aa8cc(regime);
                    bencher.iter(|| rust_b3b3a2a4261aa8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3B3A2A4261AA8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3b3a2a4261aa8cc(regime);
                    bencher.iter(|| reference_b3b3a2a4261aa8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C9E9E249DAC3A08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c9e9e249dac3a08(regime);
                    bencher.iter(|| rust_1c9e9e249dac3a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C9E9E249DAC3A08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c9e9e249dac3a08(regime);
                    bencher.iter(|| reference_1c9e9e249dac3a08(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AFE2690293EF3AE2 , REFERENCE_AFE2690293EF3AE2 , RUST_706C320BF73B6BC9 , REFERENCE_706C320BF73B6BC9 , RUST_FD57060D1A7F7E63 , REFERENCE_FD57060D1A7F7E63 , RUST_419B3942FA09E7BE , REFERENCE_419B3942FA09E7BE , RUST_3B351CEE1A4FE6F9 , REFERENCE_3B351CEE1A4FE6F9 , RUST_2CBD1C587843F209 , REFERENCE_2CBD1C587843F209 , RUST_EC9BFADED98A4002 , REFERENCE_EC9BFADED98A4002 , RUST_F3E31DCD6E0AA6CE , REFERENCE_F3E31DCD6E0AA6CE , RUST_AAC32E87F91B5DC5 , REFERENCE_AAC32E87F91B5DC5 , RUST_96A7DC0B2AFE9FEB , REFERENCE_96A7DC0B2AFE9FEB , RUST_4D8AB1860839A19D , REFERENCE_4D8AB1860839A19D , RUST_F1DC1D9EA4BD4DDA , REFERENCE_F1DC1D9EA4BD4DDA , RUST_9C499E48FB533FE4 , REFERENCE_9C499E48FB533FE4 , RUST_A82FA0D77BAF5BEE , REFERENCE_A82FA0D77BAF5BEE , RUST_01B73C43D8823AF5 , REFERENCE_01B73C43D8823AF5 , RUST_20CF7B2EFE73CCFB , REFERENCE_20CF7B2EFE73CCFB , RUST_53A2FE7521C2199F , REFERENCE_53A2FE7521C2199F , RUST_C3355555930FCE2F , REFERENCE_C3355555930FCE2F , RUST_093D8B0AFF06AB0B , REFERENCE_093D8B0AFF06AB0B , RUST_A4CA4004868DE3D2 , REFERENCE_A4CA4004868DE3D2 , RUST_7F718D2A0D2C4BB5 , REFERENCE_7F718D2A0D2C4BB5 , RUST_2BDCB54DBA415669 , REFERENCE_2BDCB54DBA415669 , RUST_B67F5C4610B448C9 , REFERENCE_B67F5C4610B448C9 , RUST_2269D6865629AB3D , REFERENCE_2269D6865629AB3D , RUST_3AFDCFA4A19A1B00 , REFERENCE_3AFDCFA4A19A1B00 , RUST_DCD33428001A343B , REFERENCE_DCD33428001A343B , RUST_929BE4C0E8441024 , REFERENCE_929BE4C0E8441024 , RUST_B2EEF9A5C3B7503D , REFERENCE_B2EEF9A5C3B7503D , RUST_FDE89B5D8F64B496 , REFERENCE_FDE89B5D8F64B496 , RUST_26BA508433CC0DA1 , REFERENCE_26BA508433CC0DA1 , RUST_B3B3A2A4261AA8CC , REFERENCE_B3B3A2A4261AA8CC , RUST_1C9E9E249DAC3A08 , REFERENCE_1C9E9E249DAC3A08] , } , } ,);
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
