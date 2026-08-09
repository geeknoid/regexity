//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_005";
regexity::regex!(Native0, "command: (.+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "command: (.+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "https:\\/\\/go-review\\.googlesource\\.com\\/c\\/go\\/\\+\\/(\\d+)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "https:\\/\\/go-review\\.googlesource\\.com\\/c\\/go\\/\\+\\/(\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "Running Suite: (?P<testsuite>[\\w]+)",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "Running Suite: (?P<testsuite>[\\w]+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "speed=(.+)[A-Z]", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "speed=(.+)[A-Z]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "using device (\\S+)\\s+\\(.*\\)\\s+-\\s+(\\d+)\\s+MiB free",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "using device (\\S+)\\s+\\(.*\\)\\s+-\\s+(\\d+)\\s+MiB free",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "@@ -(\\d+).* @@", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "@@ -(\\d+).* @@", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\[([^\\]]+)\\]\\((/[^)]*)\\)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\[([^\\]]+)\\]\\((/[^)]*)\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "WAKAPI_OIDC_PROVIDERS_(\\d+)_([A-Z_]+)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "WAKAPI_OIDC_PROVIDERS_(\\d+)_([A-Z_]+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "-A POSTROUTING -s (\\S+) -m comment --comment \"name: \\\\\"nomad\\\\\" id: \\\\\"([[:xdigit:]-]+)\\\\\"\" -j (CNI-[[:xdigit:]]+)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "-A POSTROUTING -s (\\S+) -m comment --comment \"name: \\\\\"nomad\\\\\" id: \\\\\"([[:xdigit:]-]+)\\\\\"\" -j (CNI-[[:xdigit:]]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\* '(.+)' (.+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\* '(.+)' (.+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "gcc version (\\d+)\\.(\\d+)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "gcc version (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "ticks=(\\d+) bgcounter=(\\d+)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "ticks=(\\d+) bgcounter=(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "clang version (\\d+)\\.(\\d+)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "clang version (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "yaml: line (\\d+): (.+)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "yaml: line (\\d+): (.+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\[(?P<name>[^\\]]+)\\]: (?P<value>\\d+)",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\[(?P<name>[^\\]]+)\\]: (?P<value>\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "--from-literal=([^=]+)=(\\S+)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "--from-literal=([^=]+)=(\\S+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "v(\\d+)\\.(\\d+).(\\d+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "v(\\d+)\\.(\\d+).(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\{\\{([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\}\\}",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\{\\{([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\}\\}",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<(\\w+)=([^>]+)>", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<(\\w+)=([^>]+)>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\[\\[([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\]\\]",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\[\\[([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\]\\]",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "mklink /J \"([^\"]+)\" \"([^\"]+)\"",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "mklink /J \"([^\"]+)\" \"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[([^\\]]+)\\]\\(([^\\)]+)\\)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[([^\\]]+)\\]\\(([^\\)]+)\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Ran (?P<runCount>[\\d]+) of (?P<testCount>[\\d]+) Specs? in [\\d]+\\.[\\d]+ seconds",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Ran (?P<runCount>[\\d]+) of (?P<testCount>[\\d]+) Specs? in [\\d]+\\.[\\d]+ seconds",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?s)CREATE TABLE \"(\\w+)\" \\((.*?)\\);",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?s)CREATE TABLE \"(\\w+)\" \\((.*?)\\);",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "bytes=(\\d+)-(\\d*).*", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "bytes=(\\d+)-(\\d*).*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "call:([^{]+)\\{(.*)\\}", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "call:([^{]+)\\{(.*)\\}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "CONSTRAINT \"(\\w+)\" UNIQUE \\(([^)]*)\\)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "CONSTRAINT \"(\\w+)\" UNIQUE \\(([^)]*)\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "WriteAllBytes\\('([^']+)',\\[Convert\\]::FromBase64String\\('([^']*)'\\)\\)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "WriteAllBytes\\('([^']+)',\\[Convert\\]::FromBase64String\\('([^']*)'\\)\\)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "finish=(.+)min", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "finish=(.+)min", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "/(\\d+)\\.html", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "/(\\d+)\\.html", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\[Image #(\\d+)\\]", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\[Image #(\\d+)\\]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "'(\\d+)M'", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "'(\\d+)M'", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16567usize,
        id: "dd0bcf4b637ed70e",
        pattern: "command: (.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L35",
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
        index: 16194usize,
        id: "dfc69645c86f0f58",
        pattern: "https:\\/\\/go-review\\.googlesource\\.com\\/c\\/go\\/\\+\\/(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/build/blob/f316b62ccb11623e56a33090cde1561fb2478334/internal/relui/workflows.go#L1044",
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
        index: 16700usize,
        id: "f3408da2d6834436",
        pattern: "Running Suite: (?P<testsuite>[\\w]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L189",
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
        index: 13754usize,
        id: "c06f1cc661b6094d",
        pattern: "speed=(.+)[A-Z]",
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
        index: 15730usize,
        id: "19926f2eb11bcb70",
        pattern: "using device (\\S+)\\s+\\(.*\\)\\s+-\\s+(\\d+)\\s+MiB free",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/llm/llama_server.go#L2733",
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
        index: 4544usize,
        id: "94373256f9f9d5aa",
        pattern: "@@ -(\\d+).* @@",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/internal/x/tools/diff/unified.go",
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
        index: 7355usize,
        id: "d58f562d8c56130a",
        pattern: "\\[([^\\]]+)\\]\\((/[^)]*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/config/ui.go",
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
        index: 16185usize,
        id: "0dc8e04f80e48350",
        pattern: "WAKAPI_OIDC_PROVIDERS_(\\d+)_([A-Z_]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/muety/wakapi/blob/8143ca13ade1c14959be8a79c1d736d9889013e4/config/config.go#L806",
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
        index: 3363usize,
        id: "118f4d67aca12670",
        pattern: "-A POSTROUTING -s (\\S+) -m comment --comment \"name: \\\\\"nomad\\\\\" id: \\\\\"([[:xdigit:]-]+)\\\\\"\" -j (CNI-[[:xdigit:]]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/allocrunner/networking_cni.go",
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
        index: 15775usize,
        id: "09ac2d8f19bb8125",
        pattern: "\\* '(.+)' (.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/check/definition.go#L304",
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
        index: 15686usize,
        id: "4192dbc1db5cca7e",
        pattern: "gcc version (\\d+)\\.(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/work/init.go#L408",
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
        index: 16364usize,
        id: "63d39398f4c63830",
        pattern: "ticks=(\\d+) bgcounter=(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/puhitaku/dma-cpu/blob/b9331b813bde1a7d2fd35917b5ba17bd01596908/host/dmacc/shell_test.go#L178",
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
        index: 15687usize,
        id: "6d055e085d6368ec",
        pattern: "clang version (\\d+)\\.(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/work/init.go#L411",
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
        index: 15774usize,
        id: "9bbad5f002587ac6",
        pattern: "yaml: line (\\d+): (.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/check/definition.go#L247",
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
        index: 7332usize,
        id: "dffbd2f353368bb8",
        pattern: "\\[(?P<name>[^\\]]+)\\]: (?P<value>\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/minecraft/client.go",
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
        index: 16419usize,
        id: "e1073b2b1cb4b27f",
        pattern: "--from-literal=([^=]+)=(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L57",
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
        index: 13868usize,
        id: "2a27c0ce525da409",
        pattern: "v(\\d+)\\.(\\d+).(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/build.go",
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
        index: 8509usize,
        id: "0f27a1eeed9cab0f",
        pattern: "\\{\\{([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 15720usize,
        id: "2dfd23bf65268769",
        pattern: "<(\\w+)=([^>]+)>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/model/parsers/qwen3coder.go#L405",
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
        index: 7418usize,
        id: "5f69393e0878414f",
        pattern: "\\[\\[([^\\[\\]\\{\\}\\.]+)\\.([^\\[\\]\\{\\}\\.]+)\\]\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 16515usize,
        id: "96001dbee3442bb6",
        pattern: "mklink /J \"([^\"]+)\" \"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L119",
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
        index: 7356usize,
        id: "d046cc6dadefacc4",
        pattern: "\\[([^\\]]+)\\]\\(([^\\)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internal/releaseinfo/release_info.go",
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
        index: 16702usize,
        id: "586e5d0e88f5fe8f",
        pattern: "Ran (?P<runCount>[\\d]+) of (?P<testCount>[\\d]+) Specs? in [\\d]+\\.[\\d]+ seconds",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L191",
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
        index: 15984usize,
        id: "85257f6bd5e08c1d",
        pattern: "(?s)CREATE TABLE \"(\\w+)\" \\((.*?)\\);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sky-as-code/nikki-erp/blob/b9892d1b8a75fa6f428ad00f46fab5aab4739537/modules/sales/migrations_test.go#L66",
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
        index: 13130usize,
        id: "452d8bd0fa1ca4b1",
        pattern: "bytes=(\\d+)-(\\d*).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/lfs/server.go",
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
        index: 15746usize,
        id: "74397a48e5b3f0c3",
        pattern: "call:([^{]+)\\{(.*)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/model/parsers/functiongemma.go#L161",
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
        index: 15985usize,
        id: "8223b523c270ed19",
        pattern: "CONSTRAINT \"(\\w+)\" UNIQUE \\(([^)]*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sky-as-code/nikki-erp/blob/b9892d1b8a75fa6f428ad00f46fab5aab4739537/modules/sales/migrations_test.go#L67",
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
        index: 16511usize,
        id: "acfff666e48a22cc",
        pattern: "WriteAllBytes\\('([^']+)',\\[Convert\\]::FromBase64String\\('([^']*)'\\)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/smartpcr/tf-release/blob/ca04d4d25d9021227e335ed608b1bda02f8fe0ca/test/e2e/release-RELEASE-PROVIDER/engine_core_and_manifest_state_deploy_state_machine_and_rollback_matrix_test.go#L115",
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
        index: 13289usize,
        id: "147c2bc9d99685a5",
        pattern: "finish=(.+)min",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mdstat/mdstat.go",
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
        index: 16399usize,
        id: "2c43eaea9c55daad",
        pattern: "/(\\d+)\\.html",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L31",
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
        index: 16581usize,
        id: "2cc2d4f292d8e1ff",
        pattern: "\\[Image #(\\d+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ShukunCheng/Crema/blob/18a9729705920b93c43e2abf097eceeca70061cc/internal/ui/app.go#L1247",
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
        index: 15741usize,
        id: "304bc1450cd8fa32",
        pattern: "'(\\d+)M'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/tsdb/graphite/query.go#L332",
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
    fn setup_rust_dd0bcf4b637ed70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD0BCF4B637ED70E,
        GROUP_NAME,
        "count_rust_command_dd0bcf4b637ed70e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd0bcf4b637ed70e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd0bcf4b637ed70e)]
    fn rust_dd0bcf4b637ed70e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd0bcf4b637ed70e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd0bcf4b637ed70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD0BCF4B637ED70E,
        GROUP_NAME,
        "count_rust_command_dd0bcf4b637ed70e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd0bcf4b637ed70e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd0bcf4b637ed70e)]
    fn reference_dd0bcf4b637ed70e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd0bcf4b637ed70e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfc69645c86f0f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFC69645C86F0F58,
        GROUP_NAME,
        "count_rust_https_go_review_googlesource_dfc69645c86f0f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfc69645c86f0f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfc69645c86f0f58)]
    fn rust_dfc69645c86f0f58(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfc69645c86f0f58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfc69645c86f0f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFC69645C86F0F58,
        GROUP_NAME,
        "count_rust_https_go_review_googlesource_dfc69645c86f0f58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfc69645c86f0f58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfc69645c86f0f58)]
    fn reference_dfc69645c86f0f58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfc69645c86f0f58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3408da2d6834436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3408DA2D6834436,
        GROUP_NAME,
        "count_rust_running_suite_p_testsuite_f3408da2d6834436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3408da2d6834436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3408da2d6834436)]
    fn rust_f3408da2d6834436(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3408da2d6834436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3408da2d6834436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3408DA2D6834436,
        GROUP_NAME,
        "count_rust_running_suite_p_testsuite_f3408da2d6834436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3408da2d6834436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3408da2d6834436)]
    fn reference_f3408da2d6834436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3408da2d6834436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c06f1cc661b6094d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C06F1CC661B6094D,
        GROUP_NAME,
        "count_rust_speed_a_z_c06f1cc661b6094d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c06f1cc661b6094d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c06f1cc661b6094d)]
    fn rust_c06f1cc661b6094d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c06f1cc661b6094d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c06f1cc661b6094d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C06F1CC661B6094D,
        GROUP_NAME,
        "count_rust_speed_a_z_c06f1cc661b6094d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c06f1cc661b6094d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c06f1cc661b6094d)]
    fn reference_c06f1cc661b6094d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c06f1cc661b6094d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19926f2eb11bcb70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19926F2EB11BCB70,
        GROUP_NAME,
        "count_rust_using_device_s_s_19926f2eb11bcb70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19926f2eb11bcb70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19926f2eb11bcb70)]
    fn rust_19926f2eb11bcb70(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19926f2eb11bcb70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19926f2eb11bcb70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19926F2EB11BCB70,
        GROUP_NAME,
        "count_rust_using_device_s_s_19926f2eb11bcb70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19926f2eb11bcb70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19926f2eb11bcb70)]
    fn reference_19926f2eb11bcb70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19926f2eb11bcb70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94373256f9f9d5aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_94373256F9F9D5AA, GROUP_NAME, "count_rust_d_94373256f9f9d5aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94373256f9f9d5aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94373256f9f9d5aa)]
    fn rust_94373256f9f9d5aa(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94373256f9f9d5aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94373256f9f9d5aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94373256F9F9D5AA,
        GROUP_NAME,
        "count_rust_d_94373256f9f9d5aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94373256f9f9d5aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94373256f9f9d5aa)]
    fn reference_94373256f9f9d5aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94373256f9f9d5aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d58f562d8c56130a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D58F562D8C56130A,
        GROUP_NAME,
        "count_rust_pattern_d58f562d8c56130a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d58f562d8c56130a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d58f562d8c56130a)]
    fn rust_d58f562d8c56130a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d58f562d8c56130a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d58f562d8c56130a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D58F562D8C56130A,
        GROUP_NAME,
        "count_rust_pattern_d58f562d8c56130a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d58f562d8c56130a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d58f562d8c56130a)]
    fn reference_d58f562d8c56130a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d58f562d8c56130a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dc8e04f80e48350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DC8E04F80E48350,
        GROUP_NAME,
        "count_rust_wakapi_oidc_providers_d_0dc8e04f80e48350"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dc8e04f80e48350)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dc8e04f80e48350)]
    fn rust_0dc8e04f80e48350(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dc8e04f80e48350"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dc8e04f80e48350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DC8E04F80E48350,
        GROUP_NAME,
        "count_rust_wakapi_oidc_providers_d_0dc8e04f80e48350"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dc8e04f80e48350)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dc8e04f80e48350)]
    fn reference_0dc8e04f80e48350(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dc8e04f80e48350"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_118f4d67aca12670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_118F4D67ACA12670,
        GROUP_NAME,
        "count_rust_a_postrouting_s_s_118f4d67aca12670"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::space_run(args = (8usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::alternating(args = (10usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_118f4d67aca12670)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_118f4d67aca12670)]
    fn rust_118f4d67aca12670(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_118f4d67aca12670"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_118f4d67aca12670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_118F4D67ACA12670,
        GROUP_NAME,
        "count_rust_a_postrouting_s_s_118f4d67aca12670"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_118f4d67aca12670)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_118f4d67aca12670)]
    fn reference_118f4d67aca12670(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_118f4d67aca12670"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09ac2d8f19bb8125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09AC2D8F19BB8125,
        GROUP_NAME,
        "count_rust_pattern_09ac2d8f19bb8125"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09ac2d8f19bb8125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09ac2d8f19bb8125)]
    fn rust_09ac2d8f19bb8125(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09ac2d8f19bb8125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09ac2d8f19bb8125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09AC2D8F19BB8125,
        GROUP_NAME,
        "count_rust_pattern_09ac2d8f19bb8125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09ac2d8f19bb8125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09ac2d8f19bb8125)]
    fn reference_09ac2d8f19bb8125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09ac2d8f19bb8125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4192dbc1db5cca7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4192DBC1DB5CCA7E,
        GROUP_NAME,
        "count_rust_gcc_version_d_d_4192dbc1db5cca7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4192dbc1db5cca7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4192dbc1db5cca7e)]
    fn rust_4192dbc1db5cca7e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4192dbc1db5cca7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4192dbc1db5cca7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4192DBC1DB5CCA7E,
        GROUP_NAME,
        "count_rust_gcc_version_d_d_4192dbc1db5cca7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4192dbc1db5cca7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4192dbc1db5cca7e)]
    fn reference_4192dbc1db5cca7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4192dbc1db5cca7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63d39398f4c63830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63D39398F4C63830,
        GROUP_NAME,
        "count_rust_ticks_d_bgcounter_d_63d39398f4c63830"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63d39398f4c63830)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63d39398f4c63830)]
    fn rust_63d39398f4c63830(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63d39398f4c63830"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63d39398f4c63830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63D39398F4C63830,
        GROUP_NAME,
        "count_rust_ticks_d_bgcounter_d_63d39398f4c63830"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63d39398f4c63830)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63d39398f4c63830)]
    fn reference_63d39398f4c63830(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63d39398f4c63830"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d055e085d6368ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D055E085D6368EC,
        GROUP_NAME,
        "count_rust_clang_version_d_d_6d055e085d6368ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d055e085d6368ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d055e085d6368ec)]
    fn rust_6d055e085d6368ec(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d055e085d6368ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d055e085d6368ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D055E085D6368EC,
        GROUP_NAME,
        "count_rust_clang_version_d_d_6d055e085d6368ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d055e085d6368ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d055e085d6368ec)]
    fn reference_6d055e085d6368ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d055e085d6368ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bbad5f002587ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BBAD5F002587AC6,
        GROUP_NAME,
        "count_rust_yaml_line_d_9bbad5f002587ac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bbad5f002587ac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bbad5f002587ac6)]
    fn rust_9bbad5f002587ac6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bbad5f002587ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bbad5f002587ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BBAD5F002587AC6,
        GROUP_NAME,
        "count_rust_yaml_line_d_9bbad5f002587ac6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bbad5f002587ac6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bbad5f002587ac6)]
    fn reference_9bbad5f002587ac6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bbad5f002587ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dffbd2f353368bb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFFBD2F353368BB8,
        GROUP_NAME,
        "count_rust_p_name_p_value_dffbd2f353368bb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dffbd2f353368bb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dffbd2f353368bb8)]
    fn rust_dffbd2f353368bb8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dffbd2f353368bb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dffbd2f353368bb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFBD2F353368BB8,
        GROUP_NAME,
        "count_rust_p_name_p_value_dffbd2f353368bb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dffbd2f353368bb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dffbd2f353368bb8)]
    fn reference_dffbd2f353368bb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dffbd2f353368bb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1073b2b1cb4b27f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1073B2B1CB4B27F,
        GROUP_NAME,
        "count_rust_from_literal_s_e1073b2b1cb4b27f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1073b2b1cb4b27f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1073b2b1cb4b27f)]
    fn rust_e1073b2b1cb4b27f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1073b2b1cb4b27f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1073b2b1cb4b27f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1073B2B1CB4B27F,
        GROUP_NAME,
        "count_rust_from_literal_s_e1073b2b1cb4b27f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1073b2b1cb4b27f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1073b2b1cb4b27f)]
    fn reference_e1073b2b1cb4b27f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1073b2b1cb4b27f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a27c0ce525da409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A27C0CE525DA409,
        GROUP_NAME,
        "count_rust_v_d_d_d_2a27c0ce525da409"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a27c0ce525da409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a27c0ce525da409)]
    fn rust_2a27c0ce525da409(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a27c0ce525da409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a27c0ce525da409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A27C0CE525DA409,
        GROUP_NAME,
        "count_rust_v_d_d_d_2a27c0ce525da409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a27c0ce525da409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a27c0ce525da409)]
    fn reference_2a27c0ce525da409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a27c0ce525da409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f27a1eeed9cab0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F27A1EEED9CAB0F,
        GROUP_NAME,
        "count_rust_pattern_0f27a1eeed9cab0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f27a1eeed9cab0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f27a1eeed9cab0f)]
    fn rust_0f27a1eeed9cab0f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f27a1eeed9cab0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f27a1eeed9cab0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F27A1EEED9CAB0F,
        GROUP_NAME,
        "count_rust_pattern_0f27a1eeed9cab0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f27a1eeed9cab0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f27a1eeed9cab0f)]
    fn reference_0f27a1eeed9cab0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f27a1eeed9cab0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dfd23bf65268769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2DFD23BF65268769, GROUP_NAME, "count_rust_w_2dfd23bf65268769")]
    #[bench::empty(args = (0usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dfd23bf65268769)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dfd23bf65268769)]
    fn rust_2dfd23bf65268769(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dfd23bf65268769"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dfd23bf65268769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFD23BF65268769,
        GROUP_NAME,
        "count_rust_w_2dfd23bf65268769"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dfd23bf65268769)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dfd23bf65268769)]
    fn reference_2dfd23bf65268769(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dfd23bf65268769"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f69393e0878414f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F69393E0878414F,
        GROUP_NAME,
        "count_rust_pattern_5f69393e0878414f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f69393e0878414f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f69393e0878414f)]
    fn rust_5f69393e0878414f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f69393e0878414f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f69393e0878414f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F69393E0878414F,
        GROUP_NAME,
        "count_rust_pattern_5f69393e0878414f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f69393e0878414f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f69393e0878414f)]
    fn reference_5f69393e0878414f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f69393e0878414f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96001dbee3442bb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96001DBEE3442BB6,
        GROUP_NAME,
        "count_rust_mklink_j_96001dbee3442bb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96001dbee3442bb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96001dbee3442bb6)]
    fn rust_96001dbee3442bb6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96001dbee3442bb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96001dbee3442bb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96001DBEE3442BB6,
        GROUP_NAME,
        "count_rust_mklink_j_96001dbee3442bb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96001dbee3442bb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96001dbee3442bb6)]
    fn reference_96001dbee3442bb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96001dbee3442bb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d046cc6dadefacc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D046CC6DADEFACC4,
        GROUP_NAME,
        "count_rust_pattern_d046cc6dadefacc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d046cc6dadefacc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d046cc6dadefacc4)]
    fn rust_d046cc6dadefacc4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d046cc6dadefacc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d046cc6dadefacc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D046CC6DADEFACC4,
        GROUP_NAME,
        "count_rust_pattern_d046cc6dadefacc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d046cc6dadefacc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d046cc6dadefacc4)]
    fn reference_d046cc6dadefacc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d046cc6dadefacc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_586e5d0e88f5fe8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_586E5D0E88F5FE8F,
        GROUP_NAME,
        "count_rust_ran_p_runcount_d_586e5d0e88f5fe8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_586e5d0e88f5fe8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_586e5d0e88f5fe8f)]
    fn rust_586e5d0e88f5fe8f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_586e5d0e88f5fe8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_586e5d0e88f5fe8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_586E5D0E88F5FE8F,
        GROUP_NAME,
        "count_rust_ran_p_runcount_d_586e5d0e88f5fe8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_586e5d0e88f5fe8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_586e5d0e88f5fe8f)]
    fn reference_586e5d0e88f5fe8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_586e5d0e88f5fe8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85257f6bd5e08c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85257F6BD5E08C1D,
        GROUP_NAME,
        "count_rust_s_create_table_w_85257f6bd5e08c1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85257f6bd5e08c1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85257f6bd5e08c1d)]
    fn rust_85257f6bd5e08c1d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85257f6bd5e08c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85257f6bd5e08c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85257F6BD5E08C1D,
        GROUP_NAME,
        "count_rust_s_create_table_w_85257f6bd5e08c1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85257f6bd5e08c1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85257f6bd5e08c1d)]
    fn reference_85257f6bd5e08c1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85257f6bd5e08c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_452d8bd0fa1ca4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_452D8BD0FA1CA4B1,
        GROUP_NAME,
        "count_rust_bytes_d_d_452d8bd0fa1ca4b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_452d8bd0fa1ca4b1)]
    fn rust_452d8bd0fa1ca4b1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_452d8bd0fa1ca4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_452d8bd0fa1ca4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_452D8BD0FA1CA4B1,
        GROUP_NAME,
        "count_rust_bytes_d_d_452d8bd0fa1ca4b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_452d8bd0fa1ca4b1)]
    fn reference_452d8bd0fa1ca4b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_452d8bd0fa1ca4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74397a48e5b3f0c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_74397A48E5B3F0C3, GROUP_NAME, "count_rust_call_74397a48e5b3f0c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74397a48e5b3f0c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74397a48e5b3f0c3)]
    fn rust_74397a48e5b3f0c3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74397a48e5b3f0c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74397a48e5b3f0c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74397A48E5B3F0C3,
        GROUP_NAME,
        "count_rust_call_74397a48e5b3f0c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74397a48e5b3f0c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74397a48e5b3f0c3)]
    fn reference_74397a48e5b3f0c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74397a48e5b3f0c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8223b523c270ed19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8223B523C270ED19,
        GROUP_NAME,
        "count_rust_constraint_w_unique_8223b523c270ed19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8223b523c270ed19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8223b523c270ed19)]
    fn rust_8223b523c270ed19(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8223b523c270ed19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8223b523c270ed19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8223B523C270ED19,
        GROUP_NAME,
        "count_rust_constraint_w_unique_8223b523c270ed19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8223b523c270ed19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8223b523c270ed19)]
    fn reference_8223b523c270ed19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8223b523c270ed19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acfff666e48a22cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACFFF666E48A22CC,
        GROUP_NAME,
        "count_rust_writeallbytes_convert_fromba_acfff666e48a22cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acfff666e48a22cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acfff666e48a22cc)]
    fn rust_acfff666e48a22cc(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acfff666e48a22cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acfff666e48a22cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACFFF666E48A22CC,
        GROUP_NAME,
        "count_rust_writeallbytes_convert_fromba_acfff666e48a22cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acfff666e48a22cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acfff666e48a22cc)]
    fn reference_acfff666e48a22cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acfff666e48a22cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_147c2bc9d99685a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_147C2BC9D99685A5,
        GROUP_NAME,
        "count_rust_finish_min_147c2bc9d99685a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_147c2bc9d99685a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_147c2bc9d99685a5)]
    fn rust_147c2bc9d99685a5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_147c2bc9d99685a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_147c2bc9d99685a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_147C2BC9D99685A5,
        GROUP_NAME,
        "count_rust_finish_min_147c2bc9d99685a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_147c2bc9d99685a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_147c2bc9d99685a5)]
    fn reference_147c2bc9d99685a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_147c2bc9d99685a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c43eaea9c55daad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C43EAEA9C55DAAD,
        GROUP_NAME,
        "count_rust_d_html_2c43eaea9c55daad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c43eaea9c55daad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c43eaea9c55daad)]
    fn rust_2c43eaea9c55daad(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c43eaea9c55daad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c43eaea9c55daad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C43EAEA9C55DAAD,
        GROUP_NAME,
        "count_rust_d_html_2c43eaea9c55daad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c43eaea9c55daad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c43eaea9c55daad)]
    fn reference_2c43eaea9c55daad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c43eaea9c55daad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cc2d4f292d8e1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CC2D4F292D8E1FF,
        GROUP_NAME,
        "count_rust_image_d_2cc2d4f292d8e1ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cc2d4f292d8e1ff)]
    fn rust_2cc2d4f292d8e1ff(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cc2d4f292d8e1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cc2d4f292d8e1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CC2D4F292D8E1FF,
        GROUP_NAME,
        "count_rust_image_d_2cc2d4f292d8e1ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cc2d4f292d8e1ff)]
    fn reference_2cc2d4f292d8e1ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cc2d4f292d8e1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_304bc1450cd8fa32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_304BC1450CD8FA32, GROUP_NAME, "count_rust_d_m_304bc1450cd8fa32")]
    #[bench::empty(args = (0usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_304bc1450cd8fa32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_304bc1450cd8fa32)]
    fn rust_304bc1450cd8fa32(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_304bc1450cd8fa32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_304bc1450cd8fa32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_304BC1450CD8FA32,
        GROUP_NAME,
        "count_rust_d_m_304bc1450cd8fa32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_304bc1450cd8fa32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_304bc1450cd8fa32)]
    fn reference_304bc1450cd8fa32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_304bc1450cd8fa32"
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
                criterion::BenchmarkId::new(RUST_DD0BCF4B637ED70E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd0bcf4b637ed70e(regime);
                    bencher.iter(|| rust_dd0bcf4b637ed70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD0BCF4B637ED70E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd0bcf4b637ed70e(regime);
                    bencher.iter(|| reference_dd0bcf4b637ed70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFC69645C86F0F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfc69645c86f0f58(regime);
                    bencher.iter(|| rust_dfc69645c86f0f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFC69645C86F0F58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfc69645c86f0f58(regime);
                    bencher.iter(|| reference_dfc69645c86f0f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3408DA2D6834436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3408da2d6834436(regime);
                    bencher.iter(|| rust_f3408da2d6834436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3408DA2D6834436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3408da2d6834436(regime);
                    bencher.iter(|| reference_f3408da2d6834436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C06F1CC661B6094D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c06f1cc661b6094d(regime);
                    bencher.iter(|| rust_c06f1cc661b6094d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C06F1CC661B6094D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c06f1cc661b6094d(regime);
                    bencher.iter(|| reference_c06f1cc661b6094d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19926F2EB11BCB70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19926f2eb11bcb70(regime);
                    bencher.iter(|| rust_19926f2eb11bcb70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19926F2EB11BCB70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19926f2eb11bcb70(regime);
                    bencher.iter(|| reference_19926f2eb11bcb70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94373256F9F9D5AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94373256f9f9d5aa(regime);
                    bencher.iter(|| rust_94373256f9f9d5aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94373256F9F9D5AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94373256f9f9d5aa(regime);
                    bencher.iter(|| reference_94373256f9f9d5aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D58F562D8C56130A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d58f562d8c56130a(regime);
                    bencher.iter(|| rust_d58f562d8c56130a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D58F562D8C56130A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d58f562d8c56130a(regime);
                    bencher.iter(|| reference_d58f562d8c56130a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DC8E04F80E48350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dc8e04f80e48350(regime);
                    bencher.iter(|| rust_0dc8e04f80e48350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DC8E04F80E48350.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dc8e04f80e48350(regime);
                    bencher.iter(|| reference_0dc8e04f80e48350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_118F4D67ACA12670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_118f4d67aca12670(regime);
                    bencher.iter(|| rust_118f4d67aca12670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_118F4D67ACA12670.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_118f4d67aca12670(regime);
                    bencher.iter(|| reference_118f4d67aca12670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09AC2D8F19BB8125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09ac2d8f19bb8125(regime);
                    bencher.iter(|| rust_09ac2d8f19bb8125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09AC2D8F19BB8125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09ac2d8f19bb8125(regime);
                    bencher.iter(|| reference_09ac2d8f19bb8125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4192DBC1DB5CCA7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4192dbc1db5cca7e(regime);
                    bencher.iter(|| rust_4192dbc1db5cca7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4192DBC1DB5CCA7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4192dbc1db5cca7e(regime);
                    bencher.iter(|| reference_4192dbc1db5cca7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63D39398F4C63830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63d39398f4c63830(regime);
                    bencher.iter(|| rust_63d39398f4c63830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63D39398F4C63830.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63d39398f4c63830(regime);
                    bencher.iter(|| reference_63d39398f4c63830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D055E085D6368EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d055e085d6368ec(regime);
                    bencher.iter(|| rust_6d055e085d6368ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D055E085D6368EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d055e085d6368ec(regime);
                    bencher.iter(|| reference_6d055e085d6368ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BBAD5F002587AC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bbad5f002587ac6(regime);
                    bencher.iter(|| rust_9bbad5f002587ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BBAD5F002587AC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bbad5f002587ac6(regime);
                    bencher.iter(|| reference_9bbad5f002587ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFFBD2F353368BB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dffbd2f353368bb8(regime);
                    bencher.iter(|| rust_dffbd2f353368bb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFBD2F353368BB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dffbd2f353368bb8(regime);
                    bencher.iter(|| reference_dffbd2f353368bb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1073B2B1CB4B27F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1073b2b1cb4b27f(regime);
                    bencher.iter(|| rust_e1073b2b1cb4b27f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1073B2B1CB4B27F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1073b2b1cb4b27f(regime);
                    bencher.iter(|| reference_e1073b2b1cb4b27f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A27C0CE525DA409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a27c0ce525da409(regime);
                    bencher.iter(|| rust_2a27c0ce525da409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A27C0CE525DA409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a27c0ce525da409(regime);
                    bencher.iter(|| reference_2a27c0ce525da409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F27A1EEED9CAB0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f27a1eeed9cab0f(regime);
                    bencher.iter(|| rust_0f27a1eeed9cab0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F27A1EEED9CAB0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f27a1eeed9cab0f(regime);
                    bencher.iter(|| reference_0f27a1eeed9cab0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFD23BF65268769.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dfd23bf65268769(regime);
                    bencher.iter(|| rust_2dfd23bf65268769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFD23BF65268769.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dfd23bf65268769(regime);
                    bencher.iter(|| reference_2dfd23bf65268769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F69393E0878414F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f69393e0878414f(regime);
                    bencher.iter(|| rust_5f69393e0878414f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F69393E0878414F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f69393e0878414f(regime);
                    bencher.iter(|| reference_5f69393e0878414f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96001DBEE3442BB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96001dbee3442bb6(regime);
                    bencher.iter(|| rust_96001dbee3442bb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96001DBEE3442BB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96001dbee3442bb6(regime);
                    bencher.iter(|| reference_96001dbee3442bb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D046CC6DADEFACC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d046cc6dadefacc4(regime);
                    bencher.iter(|| rust_d046cc6dadefacc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D046CC6DADEFACC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d046cc6dadefacc4(regime);
                    bencher.iter(|| reference_d046cc6dadefacc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_586E5D0E88F5FE8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_586e5d0e88f5fe8f(regime);
                    bencher.iter(|| rust_586e5d0e88f5fe8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_586E5D0E88F5FE8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_586e5d0e88f5fe8f(regime);
                    bencher.iter(|| reference_586e5d0e88f5fe8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85257F6BD5E08C1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85257f6bd5e08c1d(regime);
                    bencher.iter(|| rust_85257f6bd5e08c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85257F6BD5E08C1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85257f6bd5e08c1d(regime);
                    bencher.iter(|| reference_85257f6bd5e08c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_452D8BD0FA1CA4B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_452d8bd0fa1ca4b1(regime);
                    bencher.iter(|| rust_452d8bd0fa1ca4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_452D8BD0FA1CA4B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_452d8bd0fa1ca4b1(regime);
                    bencher.iter(|| reference_452d8bd0fa1ca4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74397A48E5B3F0C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74397a48e5b3f0c3(regime);
                    bencher.iter(|| rust_74397a48e5b3f0c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74397A48E5B3F0C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74397a48e5b3f0c3(regime);
                    bencher.iter(|| reference_74397a48e5b3f0c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8223B523C270ED19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8223b523c270ed19(regime);
                    bencher.iter(|| rust_8223b523c270ed19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8223B523C270ED19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8223b523c270ed19(regime);
                    bencher.iter(|| reference_8223b523c270ed19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACFFF666E48A22CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acfff666e48a22cc(regime);
                    bencher.iter(|| rust_acfff666e48a22cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACFFF666E48A22CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acfff666e48a22cc(regime);
                    bencher.iter(|| reference_acfff666e48a22cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_147C2BC9D99685A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_147c2bc9d99685a5(regime);
                    bencher.iter(|| rust_147c2bc9d99685a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_147C2BC9D99685A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_147c2bc9d99685a5(regime);
                    bencher.iter(|| reference_147c2bc9d99685a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C43EAEA9C55DAAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c43eaea9c55daad(regime);
                    bencher.iter(|| rust_2c43eaea9c55daad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C43EAEA9C55DAAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c43eaea9c55daad(regime);
                    bencher.iter(|| reference_2c43eaea9c55daad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CC2D4F292D8E1FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cc2d4f292d8e1ff(regime);
                    bencher.iter(|| rust_2cc2d4f292d8e1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CC2D4F292D8E1FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cc2d4f292d8e1ff(regime);
                    bencher.iter(|| reference_2cc2d4f292d8e1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_304BC1450CD8FA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_304bc1450cd8fa32(regime);
                    bencher.iter(|| rust_304bc1450cd8fa32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_304BC1450CD8FA32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_304bc1450cd8fa32(regime);
                    bencher.iter(|| reference_304bc1450cd8fa32(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DD0BCF4B637ED70E , REFERENCE_DD0BCF4B637ED70E , RUST_DFC69645C86F0F58 , REFERENCE_DFC69645C86F0F58 , RUST_F3408DA2D6834436 , REFERENCE_F3408DA2D6834436 , RUST_C06F1CC661B6094D , REFERENCE_C06F1CC661B6094D , RUST_19926F2EB11BCB70 , REFERENCE_19926F2EB11BCB70 , RUST_94373256F9F9D5AA , REFERENCE_94373256F9F9D5AA , RUST_D58F562D8C56130A , REFERENCE_D58F562D8C56130A , RUST_0DC8E04F80E48350 , REFERENCE_0DC8E04F80E48350 , RUST_118F4D67ACA12670 , REFERENCE_118F4D67ACA12670 , RUST_09AC2D8F19BB8125 , REFERENCE_09AC2D8F19BB8125 , RUST_4192DBC1DB5CCA7E , REFERENCE_4192DBC1DB5CCA7E , RUST_63D39398F4C63830 , REFERENCE_63D39398F4C63830 , RUST_6D055E085D6368EC , REFERENCE_6D055E085D6368EC , RUST_9BBAD5F002587AC6 , REFERENCE_9BBAD5F002587AC6 , RUST_DFFBD2F353368BB8 , REFERENCE_DFFBD2F353368BB8 , RUST_E1073B2B1CB4B27F , REFERENCE_E1073B2B1CB4B27F , RUST_2A27C0CE525DA409 , REFERENCE_2A27C0CE525DA409 , RUST_0F27A1EEED9CAB0F , REFERENCE_0F27A1EEED9CAB0F , RUST_2DFD23BF65268769 , REFERENCE_2DFD23BF65268769 , RUST_5F69393E0878414F , REFERENCE_5F69393E0878414F , RUST_96001DBEE3442BB6 , REFERENCE_96001DBEE3442BB6 , RUST_D046CC6DADEFACC4 , REFERENCE_D046CC6DADEFACC4 , RUST_586E5D0E88F5FE8F , REFERENCE_586E5D0E88F5FE8F , RUST_85257F6BD5E08C1D , REFERENCE_85257F6BD5E08C1D , RUST_452D8BD0FA1CA4B1 , REFERENCE_452D8BD0FA1CA4B1 , RUST_74397A48E5B3F0C3 , REFERENCE_74397A48E5B3F0C3 , RUST_8223B523C270ED19 , REFERENCE_8223B523C270ED19 , RUST_ACFFF666E48A22CC , REFERENCE_ACFFF666E48A22CC , RUST_147C2BC9D99685A5 , REFERENCE_147C2BC9D99685A5 , RUST_2C43EAEA9C55DAAD , REFERENCE_2C43EAEA9C55DAAD , RUST_2CC2D4F292D8E1FF , REFERENCE_2CC2D4F292D8E1FF , RUST_304BC1450CD8FA32 , REFERENCE_304BC1450CD8FA32] , } , } ,);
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
