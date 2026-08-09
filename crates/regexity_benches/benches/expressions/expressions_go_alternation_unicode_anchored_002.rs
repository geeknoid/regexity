//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^bandwidth\\.monitor\\..+?\\.(name|vcpus|node_count)$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^bandwidth\\.monitor\\..+?\\.(name|vcpus|node_count)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^cache\\.monitor\\..+?\\.bank\\..+?\\.(id|bytes)$",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^cache\\.monitor\\..+?\\.bank\\..+?\\.(id|bytes)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^bandwidth\\.monitor\\..+?\\.node\\..+?\\.(id|bytes_local|bytes_total)$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^bandwidth\\.monitor\\..+?\\.node\\..+?\\.(id|bytes_local|bytes_total)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^arn:[a-z-]*:(acm|iam):[a-z0-9-]*:\\d{12}:(certificate|server-certificate)/[0-9A-Za-z_/-]*$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^arn:[a-z-]*:(acm|iam):[a-z0-9-]*:\\d{12}:(certificate|server-certificate)/[0-9A-Za-z_/-]*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^eval(?:_(fail|warn|info))?\\s+range\\s+from\\s+(.+)\\s+to\\s+(.+)\\s+step\\s+(.+?)\\s+(.+)$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^eval(?:_(fail|warn|info))?\\s+range\\s+from\\s+(.+)\\s+to\\s+(.+)\\s+step\\s+(.+?)\\s+(.+)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:.*Request|Completion|UpdateRef|ParentExecution|WorkflowState|ExecutionInfo|ExecutionState)$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:.*Request|Completion|UpdateRef|ParentExecution|WorkflowState|ExecutionInfo|ExecutionState)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[^`].*?[`]+.*?[^`]$|^[`].*[`]+.*[`]$|^[`]+.*[^`]$|^[^`].*[`]+$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[^`].*?[`]+.*?[^`]$|^[`].*[`]+.*[`]$|^[`]+.*[^`]$|^[^`].*[`]+$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^## `([^)]+)\\(\\)` and `([^)]+)\\(\\)`\n$|^## `(.+)\\(\\)`\n$|^## (Trigonometric Functions)\n$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^## `([^)]+)\\(\\)` and `([^)]+)\\(\\)`\n$|^## `(.+)\\(\\)`\n$|^## (Trigonometric Functions)\n$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\{\\.?([^{}]+)\\}$|^\\.?([^{}]+)$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\{\\.?([^{}]+)\\}$|^\\.?([^{}]+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?i:[a-z0-9]|[a-z0-9][a-z0-9\\-]{0,61}[a-z0-9])$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?i:[a-z0-9]|[a-z0-9][a-z0-9\\-]{0,61}[a-z0-9])$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?m)^(\\s*--.*|\\s*)$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?m)^(\\s*--.*|\\s*)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?m)^(Chunk ID: [0-9a-f]+|Wall time: [\\d.]+ seconds|Process exited with code -?\\d+|Process running with session ID \\d+|Original token count: \\d+)\\s*$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?m)^(Chunk ID: [0-9a-f]+|Wall time: [\\d.]+ seconds|Process exited with code -?\\d+|Process running with session ID \\d+|Original token count: \\d+)\\s*$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?m)^\\s*(?:tcp6|udp6)\\s+.*\\s+", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?m)^\\s*(?:tcp6|udp6)\\s+.*\\s+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?m)^\\s*(?:tcp|udp)\\s+.*\\s+", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?m)^\\s*(?:tcp|udp)\\s+.*\\s+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)^// (Code|This file is) [Gg]enerated.*DO NOT EDIT",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?m)^// (Code|This file is) [Gg]enerated.*DO NOT EDIT",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?m)^\\*\\*\\* (?:Add|Update|Delete) File: (.+\\.md)\\s*$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?m)^\\*\\*\\* (?:Add|Update|Delete) File: (.+\\.md)\\s*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?i)\\b((rus\\.eng|ita\\.eng))\\b", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?i)\\b((rus\\.eng|ita\\.eng))\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?i)\\b((MKV|AVI|MP4))\\b", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?i)\\b((MKV|AVI|MP4))\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)\\b(authorization\\s*[:=]\\s*)(?:Bearer|Basic)\\s+[^\\s,;]+",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?i)\\b(authorization\\s*[:=]\\s*)(?:Bearer|Basic)\\s+[^\\s,;]+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b((?:file|dir):\\S+) in ", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b((?:file|dir):\\S+) in ", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)\\b(GET|POST|PUT|PATCH|DELETE)\\s*[:\\-]?\\s+(/[A-Za-z0-9_\\-{}:./]*)",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?i)\\b(GET|POST|PUT|PATCH|DELETE)\\s*[:\\-]?\\s+(/[A-Za-z0-9_\\-{}:./]*)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\b(5\\d{2}|429)\\b", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\b(5\\d{2}|429)\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)\\borg(?:anisationsnummer|\\.?\\s?nr)\\.?\\s*:?\\s*\\d{6}-\\d{4}\\b",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?i)\\borg(?:anisationsnummer|\\.?\\s?nr)\\.?\\s*:?\\s*\\d{6}-\\d{4}\\b",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)\\bIČO?\\s*[:#]?\\s*(?:\\d{3}\\s?\\d{2}\\s?\\d{3}|\\d{8})\\b",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?i)\\bIČO?\\s*[:#]?\\s*(?:\\d{3}\\s?\\d{2}\\s?\\d{3}|\\d{8})\\b",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)\\b\\S+\\.(?:rpp|lua|ini|cfg|conf)\\b",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)\\b\\S+\\.(?:rpp|lua|ini|cfg|conf)\\b",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)\\bSIRET\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\s?(?:\\d{5}|\\d{3}\\s?\\d{2})\\b",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i)\\bSIRET\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\s?(?:\\d{5}|\\d{3}\\s?\\d{2})\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\bLT(\\d{9}|\\d{12})\\b", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\bLT(\\d{9}|\\d{12})\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\bno\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\bprovided\\b",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\bno\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\bprovided\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\binsufficient[\\s_-]?(scope|permission|privilege)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\binsufficient[\\s_-]?(scope|permission|privilege)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\brequires?\\s+(elevated|admin|enterprise|business|workspace|enterprise[\\s_-]?tier)",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\brequires?\\s+(elevated|admin|enterprise|business|workspace|enterprise[\\s_-]?tier)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)\\b(?:command|command_id|cmd_id|account|account_id)\\s*[=:]\\s*\\S+",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?i)\\b(?:command|command_id|cmd_id|account|account_id)\\s*[=:]\\s*\\S+",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?i)\\b(?:https?|file)://\\S+", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?i)\\b(?:https?|file)://\\S+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12393usize,
        id: "cd23b2cc35043371",
        pattern: "^bandwidth\\.monitor\\..+?\\.(name|vcpus|node_count)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/libvirt/libvirt_metric_format.go",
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
        index: 12415usize,
        id: "29d6bafa11014b58",
        pattern: "^cache\\.monitor\\..+?\\.bank\\..+?\\.(id|bytes)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/libvirt/libvirt_metric_format.go",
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
        index: 12394usize,
        id: "eae9612506fd8a93",
        pattern: "^bandwidth\\.monitor\\..+?\\.node\\..+?\\.(id|bytes_local|bytes_total)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/libvirt/libvirt_metric_format.go",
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
        index: 16500usize,
        id: "134cb28b745a93f3",
        pattern: "^arn:[a-z-]*:(acm|iam):[a-z0-9-]*:\\d{12}:(certificate|server-certificate)/[0-9A-Za-z_/-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tagumasa/vorpalstacks/blob/0cd52f38e8269f9a9c84da0ac2dc06b782f89dce/internal/services/aws/appsync/validators.go#L312",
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
        index: 12496usize,
        id: "04a293f5cb238567",
        pattern: "^eval(?:_(fail|warn|info))?\\s+range\\s+from\\s+(.+)\\s+to\\s+(.+)\\s+step\\s+(.+?)\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 9056usize,
        id: "fcea743e7a0a8a03",
        pattern: "^(?:.*Request|Completion|UpdateRef|ParentExecution|WorkflowState|ExecutionInfo|ExecutionState)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/cmd/tools/genrpcserverinterceptors/main.go",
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
        index: 11399usize,
        id: "982abe3ced31a469",
        pattern: "^[^`].*?[`]+.*?[^`]$|^[`].*[`]+.*[`]$|^[`]+.*[^`]$|^[^`].*[`]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/iotdb/iotdb.go",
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
        index: 8663usize,
        id: "d5378feb02399653",
        pattern: "^## `([^)]+)\\(\\)` and `([^)]+)\\(\\)`\n$|^## `(.+)\\(\\)`\n$|^## (Trigonometric Functions)\n$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/web/ui/mantine-ui/src/promql/tools/gen_functions_docs/main.go",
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
        index: 12327usize,
        id: "add9a269b274b9a3",
        pattern: "^\\{\\.?([^{}]+)\\}$|^\\.?([^{}]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/get/customcolumn.go",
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
        index: 9513usize,
        id: "3fd809f93d581baa",
        pattern: "^(?i:[a-z0-9]|[a-z0-9][a-z0-9\\-]{0,61}[a-z0-9])$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/services.go",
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
        index: 1667usize,
        id: "612c3770aa230a87",
        pattern: "(?m)^(\\s*--.*|\\s*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/popx/migration_box.go",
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
        index: 16352usize,
        id: "78652b1f8975b75c",
        pattern: "(?m)^(Chunk ID: [0-9a-f]+|Wall time: [\\d.]+ seconds|Process exited with code -?\\d+|Process running with session ID \\d+|Original token count: \\d+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AwaisCh360/Office-Test/blob/6b666cc5c0e7c8f8bf0c67955bb3a7de3d46e0bb/strix/strix/interface/tui/internal/render/terminal.go#L23",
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
        index: 15832usize,
        id: "488211e675e6da2f",
        pattern: "(?m)^\\s*(?:tcp6|udp6)\\s+.*\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L1282",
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
        index: 15831usize,
        id: "f9901b3cc56ee86d",
        pattern: "(?m)^\\s*(?:tcp|udp)\\s+.*\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L1257",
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
        index: 1672usize,
        id: "a13fb01157bd86c4",
        pattern: "(?m)^// (Code|This file is) [Gg]enerated.*DO NOT EDIT",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/tools/lint-go-all.go",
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
        index: 16334usize,
        id: "40bd0421e6494eb7",
        pattern: "(?m)^\\*\\*\\* (?:Add|Update|Delete) File: (.+\\.md)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LEFTEQ/ClaudikPublic/blob/dd9e63b65c617ecfb4c7f3e3ab4e29ac25ead826/hooks/memory-lint-src/hook.go#L26",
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
        index: 15911usize,
        id: "ba93102837455df6",
        pattern: "(?i)\\b((rus\\.eng|ita\\.eng))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L32",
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
        index: 15913usize,
        id: "e23bf601ac7253fb",
        pattern: "(?i)\\b((MKV|AVI|MP4))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L34",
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
        index: 16030usize,
        id: "e5b77ea1da66b6a7",
        pattern: "(?i)\\b(authorization\\s*[:=]\\s*)(?:Bearer|Basic)\\s+[^\\s,;]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/errors/errors.go#L789",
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
        index: 7569usize,
        id: "e6e089b97d9192b8",
        pattern: "\\b((?:file|dir):\\S+) in ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/imgconf/dockerfile/dockerfile.go",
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
        index: 16687usize,
        id: "0a770e70ba0306e3",
        pattern: "(?i)\\b(GET|POST|PUT|PATCH|DELETE)\\s*[:\\-]?\\s+(/[A-Za-z0-9_\\-{}:./]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L64",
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
        index: 7578usize,
        id: "31a3c218f99ba526",
        pattern: "\\b(5\\d{2}|429)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/tools/pipeline/internal/pkg/github/errors.go",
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
        index: 16292usize,
        id: "8dadcd77b883d5c9",
        pattern: "(?i)\\borg(?:anisationsnummer|\\.?\\s?nr)\\.?\\s*:?\\s*\\d{6}-\\d{4}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L289",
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
        index: 16295usize,
        id: "1eedcfaa42fa85c5",
        pattern: "(?i)\\bIČO?\\s*[:#]?\\s*(?:\\d{3}\\s?\\d{2}\\s?\\d{3}|\\d{8})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L341",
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
        index: 16496usize,
        id: "70c829444e66c4ec",
        pattern: "(?i)\\b\\S+\\.(?:rpp|lua|ini|cfg|conf)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L29",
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
        index: 16278usize,
        id: "3873ff3557462216",
        pattern: "(?i)\\bSIRET\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\s?(?:\\d{5}|\\d{3}\\s?\\d{2})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L158",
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
        index: 16256usize,
        id: "a380fa12ef962366",
        pattern: "\\bLT(\\d{9}|\\d{12})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L61",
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
        index: 15813usize,
        id: "79a80971cfc654f8",
        pattern: "\\bno\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\bprovided\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L430",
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
        index: 15805usize,
        id: "81d8265cacd42cf7",
        pattern: "\\binsufficient[\\s_-]?(scope|permission|privilege)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L399",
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
        index: 15808usize,
        id: "04fc8e6a5dc8069b",
        pattern: "\\brequires?\\s+(elevated|admin|enterprise|business|workspace|enterprise[\\s_-]?tier)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L402",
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
        index: 16494usize,
        id: "289cec88dc3806b9",
        pattern: "(?i)\\b(?:command|command_id|cmd_id|account|account_id)\\s*[=:]\\s*\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L27",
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
        index: 16490usize,
        id: "524ee9eaec028bf8",
        pattern: "(?i)\\b(?:https?|file)://\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L23",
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
    fn setup_rust_cd23b2cc35043371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD23B2CC35043371,
        GROUP_NAME,
        "count_rust_bandwidth_monitor_name_vcpus_cd23b2cc35043371"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd23b2cc35043371)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd23b2cc35043371)]
    fn rust_cd23b2cc35043371(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd23b2cc35043371"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd23b2cc35043371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD23B2CC35043371,
        GROUP_NAME,
        "count_rust_bandwidth_monitor_name_vcpus_cd23b2cc35043371"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd23b2cc35043371)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd23b2cc35043371)]
    fn reference_cd23b2cc35043371(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd23b2cc35043371"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29d6bafa11014b58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29D6BAFA11014B58,
        GROUP_NAME,
        "count_rust_cache_monitor_bank_id_29d6bafa11014b58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29d6bafa11014b58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29d6bafa11014b58)]
    fn rust_29d6bafa11014b58(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29d6bafa11014b58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29d6bafa11014b58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29D6BAFA11014B58,
        GROUP_NAME,
        "count_rust_cache_monitor_bank_id_29d6bafa11014b58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29d6bafa11014b58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29d6bafa11014b58)]
    fn reference_29d6bafa11014b58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29d6bafa11014b58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eae9612506fd8a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAE9612506FD8A93,
        GROUP_NAME,
        "count_rust_bandwidth_monitor_node_id_eae9612506fd8a93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eae9612506fd8a93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eae9612506fd8a93)]
    fn rust_eae9612506fd8a93(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eae9612506fd8a93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eae9612506fd8a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAE9612506FD8A93,
        GROUP_NAME,
        "count_rust_bandwidth_monitor_node_id_eae9612506fd8a93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eae9612506fd8a93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eae9612506fd8a93)]
    fn reference_eae9612506fd8a93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eae9612506fd8a93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_134cb28b745a93f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_134CB28B745A93F3,
        GROUP_NAME,
        "count_rust_arn_a_z_acm_134cb28b745a93f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_134cb28b745a93f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_134cb28b745a93f3)]
    fn rust_134cb28b745a93f3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_134cb28b745a93f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_134cb28b745a93f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_134CB28B745A93F3,
        GROUP_NAME,
        "count_rust_arn_a_z_acm_134cb28b745a93f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_134cb28b745a93f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_134cb28b745a93f3)]
    fn reference_134cb28b745a93f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_134cb28b745a93f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04a293f5cb238567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04A293F5CB238567,
        GROUP_NAME,
        "count_rust_eval_fail_warn_info_04a293f5cb238567"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04a293f5cb238567)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04a293f5cb238567)]
    fn rust_04a293f5cb238567(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04a293f5cb238567"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04a293f5cb238567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04A293F5CB238567,
        GROUP_NAME,
        "count_rust_eval_fail_warn_info_04a293f5cb238567"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04a293f5cb238567)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04a293f5cb238567)]
    fn reference_04a293f5cb238567(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04a293f5cb238567"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcea743e7a0a8a03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCEA743E7A0A8A03,
        GROUP_NAME,
        "count_rust_request_completion_updateref_fcea743e7a0a8a03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcea743e7a0a8a03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcea743e7a0a8a03)]
    fn rust_fcea743e7a0a8a03(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcea743e7a0a8a03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcea743e7a0a8a03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCEA743E7A0A8A03,
        GROUP_NAME,
        "count_rust_request_completion_updateref_fcea743e7a0a8a03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcea743e7a0a8a03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcea743e7a0a8a03)]
    fn reference_fcea743e7a0a8a03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcea743e7a0a8a03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_982abe3ced31a469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_982ABE3CED31A469,
        GROUP_NAME,
        "count_rust_pattern_982abe3ced31a469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_982abe3ced31a469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_982abe3ced31a469)]
    fn rust_982abe3ced31a469(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_982abe3ced31a469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_982abe3ced31a469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_982ABE3CED31A469,
        GROUP_NAME,
        "count_rust_pattern_982abe3ced31a469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_982abe3ced31a469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_982abe3ced31a469)]
    fn reference_982abe3ced31a469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_982abe3ced31a469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5378feb02399653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5378FEB02399653,
        GROUP_NAME,
        "count_rust_and_trigonometric_functions_d5378feb02399653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5378feb02399653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5378feb02399653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5378feb02399653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5378feb02399653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5378feb02399653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5378feb02399653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5378feb02399653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5378feb02399653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5378feb02399653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5378feb02399653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5378feb02399653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5378feb02399653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5378feb02399653)]
    fn rust_d5378feb02399653(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5378feb02399653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5378feb02399653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5378FEB02399653,
        GROUP_NAME,
        "count_rust_and_trigonometric_functions_d5378feb02399653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5378feb02399653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5378feb02399653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5378feb02399653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5378feb02399653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5378feb02399653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5378feb02399653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5378feb02399653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5378feb02399653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5378feb02399653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5378feb02399653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5378feb02399653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5378feb02399653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5378feb02399653)]
    fn reference_d5378feb02399653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5378feb02399653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_add9a269b274b9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADD9A269B274B9A3,
        GROUP_NAME,
        "count_rust_pattern_add9a269b274b9a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_add9a269b274b9a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_add9a269b274b9a3)]
    fn rust_add9a269b274b9a3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_add9a269b274b9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_add9a269b274b9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADD9A269B274B9A3,
        GROUP_NAME,
        "count_rust_pattern_add9a269b274b9a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_add9a269b274b9a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_add9a269b274b9a3)]
    fn reference_add9a269b274b9a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_add9a269b274b9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fd809f93d581baa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FD809F93D581BAA,
        GROUP_NAME,
        "count_rust_i_a_z0_9_3fd809f93d581baa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fd809f93d581baa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fd809f93d581baa)]
    fn rust_3fd809f93d581baa(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fd809f93d581baa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fd809f93d581baa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FD809F93D581BAA,
        GROUP_NAME,
        "count_rust_i_a_z0_9_3fd809f93d581baa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fd809f93d581baa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fd809f93d581baa)]
    fn reference_3fd809f93d581baa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fd809f93d581baa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_612c3770aa230a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_612C3770AA230A87, GROUP_NAME, "count_rust_m_s_s_612c3770aa230a87")]
    #[bench::empty(args = (0usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_612c3770aa230a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_612c3770aa230a87)]
    fn rust_612c3770aa230a87(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_612c3770aa230a87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_612c3770aa230a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_612C3770AA230A87,
        GROUP_NAME,
        "count_rust_m_s_s_612c3770aa230a87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_612c3770aa230a87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_612c3770aa230a87)]
    fn reference_612c3770aa230a87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_612c3770aa230a87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78652b1f8975b75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78652B1F8975B75C,
        GROUP_NAME,
        "count_rust_m_chunk_id_0_78652b1f8975b75c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78652b1f8975b75c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78652b1f8975b75c)]
    fn rust_78652b1f8975b75c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78652b1f8975b75c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78652b1f8975b75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78652B1F8975B75C,
        GROUP_NAME,
        "count_rust_m_chunk_id_0_78652b1f8975b75c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78652b1f8975b75c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78652b1f8975b75c)]
    fn reference_78652b1f8975b75c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78652b1f8975b75c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_488211e675e6da2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_488211E675E6DA2F,
        GROUP_NAME,
        "count_rust_m_s_tcp6_udp6_488211e675e6da2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_488211e675e6da2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_488211e675e6da2f)]
    fn rust_488211e675e6da2f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_488211e675e6da2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_488211e675e6da2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_488211E675E6DA2F,
        GROUP_NAME,
        "count_rust_m_s_tcp6_udp6_488211e675e6da2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_488211e675e6da2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_488211e675e6da2f)]
    fn reference_488211e675e6da2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_488211e675e6da2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9901b3cc56ee86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9901B3CC56EE86D,
        GROUP_NAME,
        "count_rust_m_s_tcp_udp_f9901b3cc56ee86d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9901b3cc56ee86d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9901b3cc56ee86d)]
    fn rust_f9901b3cc56ee86d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9901b3cc56ee86d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9901b3cc56ee86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9901B3CC56EE86D,
        GROUP_NAME,
        "count_rust_m_s_tcp_udp_f9901b3cc56ee86d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9901b3cc56ee86d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9901b3cc56ee86d)]
    fn reference_f9901b3cc56ee86d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9901b3cc56ee86d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a13fb01157bd86c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A13FB01157BD86C4,
        GROUP_NAME,
        "count_rust_m_code_this_file_a13fb01157bd86c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a13fb01157bd86c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a13fb01157bd86c4)]
    fn rust_a13fb01157bd86c4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a13fb01157bd86c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a13fb01157bd86c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A13FB01157BD86C4,
        GROUP_NAME,
        "count_rust_m_code_this_file_a13fb01157bd86c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a13fb01157bd86c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a13fb01157bd86c4)]
    fn reference_a13fb01157bd86c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a13fb01157bd86c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40bd0421e6494eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40BD0421E6494EB7,
        GROUP_NAME,
        "count_rust_m_add_update_delete_40bd0421e6494eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40bd0421e6494eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40bd0421e6494eb7)]
    fn rust_40bd0421e6494eb7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40bd0421e6494eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40bd0421e6494eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40BD0421E6494EB7,
        GROUP_NAME,
        "count_rust_m_add_update_delete_40bd0421e6494eb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40bd0421e6494eb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40bd0421e6494eb7)]
    fn reference_40bd0421e6494eb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40bd0421e6494eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba93102837455df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA93102837455DF6,
        GROUP_NAME,
        "count_rust_i_b_rus_eng_ba93102837455df6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba93102837455df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba93102837455df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba93102837455df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba93102837455df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba93102837455df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba93102837455df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba93102837455df6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba93102837455df6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba93102837455df6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba93102837455df6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba93102837455df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba93102837455df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba93102837455df6)]
    fn rust_ba93102837455df6(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba93102837455df6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba93102837455df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA93102837455DF6,
        GROUP_NAME,
        "count_rust_i_b_rus_eng_ba93102837455df6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba93102837455df6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba93102837455df6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba93102837455df6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba93102837455df6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba93102837455df6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba93102837455df6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba93102837455df6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba93102837455df6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba93102837455df6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba93102837455df6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba93102837455df6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba93102837455df6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba93102837455df6)]
    fn reference_ba93102837455df6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba93102837455df6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e23bf601ac7253fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E23BF601AC7253FB,
        GROUP_NAME,
        "count_rust_i_b_mkv_avi_e23bf601ac7253fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e23bf601ac7253fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e23bf601ac7253fb)]
    fn rust_e23bf601ac7253fb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e23bf601ac7253fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e23bf601ac7253fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E23BF601AC7253FB,
        GROUP_NAME,
        "count_rust_i_b_mkv_avi_e23bf601ac7253fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e23bf601ac7253fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e23bf601ac7253fb)]
    fn reference_e23bf601ac7253fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e23bf601ac7253fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5b77ea1da66b6a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5B77EA1DA66B6A7,
        GROUP_NAME,
        "count_rust_i_b_authorization_s_e5b77ea1da66b6a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5b77ea1da66b6a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5b77ea1da66b6a7)]
    fn rust_e5b77ea1da66b6a7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5b77ea1da66b6a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5b77ea1da66b6a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5B77EA1DA66B6A7,
        GROUP_NAME,
        "count_rust_i_b_authorization_s_e5b77ea1da66b6a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5b77ea1da66b6a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5b77ea1da66b6a7)]
    fn reference_e5b77ea1da66b6a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5b77ea1da66b6a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6e089b97d9192b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6E089B97D9192B8,
        GROUP_NAME,
        "count_rust_b_file_dir_s_e6e089b97d9192b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6e089b97d9192b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6e089b97d9192b8)]
    fn rust_e6e089b97d9192b8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6e089b97d9192b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6e089b97d9192b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6E089B97D9192B8,
        GROUP_NAME,
        "count_rust_b_file_dir_s_e6e089b97d9192b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6e089b97d9192b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6e089b97d9192b8)]
    fn reference_e6e089b97d9192b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6e089b97d9192b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a770e70ba0306e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A770E70BA0306E3,
        GROUP_NAME,
        "count_rust_i_b_get_post_0a770e70ba0306e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a770e70ba0306e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a770e70ba0306e3)]
    fn rust_0a770e70ba0306e3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a770e70ba0306e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a770e70ba0306e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A770E70BA0306E3,
        GROUP_NAME,
        "count_rust_i_b_get_post_0a770e70ba0306e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a770e70ba0306e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a770e70ba0306e3)]
    fn reference_0a770e70ba0306e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a770e70ba0306e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31a3c218f99ba526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31A3C218F99BA526,
        GROUP_NAME,
        "count_rust_b_5_d_2_31a3c218f99ba526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31a3c218f99ba526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31a3c218f99ba526)]
    fn rust_31a3c218f99ba526(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31a3c218f99ba526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31a3c218f99ba526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31A3C218F99BA526,
        GROUP_NAME,
        "count_rust_b_5_d_2_31a3c218f99ba526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31a3c218f99ba526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31a3c218f99ba526)]
    fn reference_31a3c218f99ba526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31a3c218f99ba526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dadcd77b883d5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DADCD77B883D5C9,
        GROUP_NAME,
        "count_rust_i_borg_anisationsnummer_s_8dadcd77b883d5c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dadcd77b883d5c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dadcd77b883d5c9)]
    fn rust_8dadcd77b883d5c9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dadcd77b883d5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dadcd77b883d5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DADCD77B883D5C9,
        GROUP_NAME,
        "count_rust_i_borg_anisationsnummer_s_8dadcd77b883d5c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dadcd77b883d5c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dadcd77b883d5c9)]
    fn reference_8dadcd77b883d5c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dadcd77b883d5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1eedcfaa42fa85c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EEDCFAA42FA85C5,
        GROUP_NAME,
        "count_rust_i_bi_o_s_1eedcfaa42fa85c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1eedcfaa42fa85c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1eedcfaa42fa85c5)]
    fn rust_1eedcfaa42fa85c5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1eedcfaa42fa85c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eedcfaa42fa85c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EEDCFAA42FA85C5,
        GROUP_NAME,
        "count_rust_i_bi_o_s_1eedcfaa42fa85c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eedcfaa42fa85c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eedcfaa42fa85c5)]
    fn reference_1eedcfaa42fa85c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eedcfaa42fa85c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70c829444e66c4ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70C829444E66C4EC,
        GROUP_NAME,
        "count_rust_i_b_s_rpp_70c829444e66c4ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70c829444e66c4ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70c829444e66c4ec)]
    fn rust_70c829444e66c4ec(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70c829444e66c4ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70c829444e66c4ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70C829444E66C4EC,
        GROUP_NAME,
        "count_rust_i_b_s_rpp_70c829444e66c4ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70c829444e66c4ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70c829444e66c4ec)]
    fn reference_70c829444e66c4ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70c829444e66c4ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3873ff3557462216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3873FF3557462216,
        GROUP_NAME,
        "count_rust_i_bsiret_s_s_3873ff3557462216"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3873ff3557462216)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3873ff3557462216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3873ff3557462216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3873ff3557462216)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3873ff3557462216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3873ff3557462216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3873ff3557462216)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3873ff3557462216)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3873ff3557462216)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3873ff3557462216)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3873ff3557462216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3873ff3557462216)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3873ff3557462216)]
    fn rust_3873ff3557462216(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3873ff3557462216"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3873ff3557462216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3873FF3557462216,
        GROUP_NAME,
        "count_rust_i_bsiret_s_s_3873ff3557462216"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3873ff3557462216)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3873ff3557462216)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3873ff3557462216)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3873ff3557462216)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3873ff3557462216)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3873ff3557462216)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3873ff3557462216)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3873ff3557462216)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3873ff3557462216)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3873ff3557462216)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3873ff3557462216)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3873ff3557462216)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3873ff3557462216)]
    fn reference_3873ff3557462216(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3873ff3557462216"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a380fa12ef962366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A380FA12EF962366,
        GROUP_NAME,
        "count_rust_blt_d_9_d_a380fa12ef962366"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a380fa12ef962366)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a380fa12ef962366)]
    fn rust_a380fa12ef962366(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a380fa12ef962366"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a380fa12ef962366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A380FA12EF962366,
        GROUP_NAME,
        "count_rust_blt_d_9_d_a380fa12ef962366"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a380fa12ef962366)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a380fa12ef962366)]
    fn reference_a380fa12ef962366(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a380fa12ef962366"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79a80971cfc654f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79A80971CFC654F8,
        GROUP_NAME,
        "count_rust_bno_s_argument_parameter_79a80971cfc654f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79a80971cfc654f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79a80971cfc654f8)]
    fn rust_79a80971cfc654f8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79a80971cfc654f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79a80971cfc654f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79A80971CFC654F8,
        GROUP_NAME,
        "count_rust_bno_s_argument_parameter_79a80971cfc654f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79a80971cfc654f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79a80971cfc654f8)]
    fn reference_79a80971cfc654f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79a80971cfc654f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81d8265cacd42cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81D8265CACD42CF7,
        GROUP_NAME,
        "count_rust_binsufficient_s_scope_permis_81d8265cacd42cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81d8265cacd42cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81d8265cacd42cf7)]
    fn rust_81d8265cacd42cf7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81d8265cacd42cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81d8265cacd42cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81D8265CACD42CF7,
        GROUP_NAME,
        "count_rust_binsufficient_s_scope_permis_81d8265cacd42cf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81d8265cacd42cf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81d8265cacd42cf7)]
    fn reference_81d8265cacd42cf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81d8265cacd42cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04fc8e6a5dc8069b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04FC8E6A5DC8069B,
        GROUP_NAME,
        "count_rust_brequires_s_elevated_admin_04fc8e6a5dc8069b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04fc8e6a5dc8069b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04fc8e6a5dc8069b)]
    fn rust_04fc8e6a5dc8069b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04fc8e6a5dc8069b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04fc8e6a5dc8069b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04FC8E6A5DC8069B,
        GROUP_NAME,
        "count_rust_brequires_s_elevated_admin_04fc8e6a5dc8069b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04fc8e6a5dc8069b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04fc8e6a5dc8069b)]
    fn reference_04fc8e6a5dc8069b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04fc8e6a5dc8069b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_289cec88dc3806b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_289CEC88DC3806B9,
        GROUP_NAME,
        "count_rust_i_b_command_command_289cec88dc3806b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_289cec88dc3806b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_289cec88dc3806b9)]
    fn rust_289cec88dc3806b9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_289cec88dc3806b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_289cec88dc3806b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_289CEC88DC3806B9,
        GROUP_NAME,
        "count_rust_i_b_command_command_289cec88dc3806b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_289cec88dc3806b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_289cec88dc3806b9)]
    fn reference_289cec88dc3806b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_289cec88dc3806b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_524ee9eaec028bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_524EE9EAEC028BF8,
        GROUP_NAME,
        "count_rust_i_b_https_file_524ee9eaec028bf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_524ee9eaec028bf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_524ee9eaec028bf8)]
    fn rust_524ee9eaec028bf8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_524ee9eaec028bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_524ee9eaec028bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_524EE9EAEC028BF8,
        GROUP_NAME,
        "count_rust_i_b_https_file_524ee9eaec028bf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_524ee9eaec028bf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_524ee9eaec028bf8)]
    fn reference_524ee9eaec028bf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_524ee9eaec028bf8"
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
                criterion::BenchmarkId::new(RUST_CD23B2CC35043371.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd23b2cc35043371(regime);
                    bencher.iter(|| rust_cd23b2cc35043371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD23B2CC35043371.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd23b2cc35043371(regime);
                    bencher.iter(|| reference_cd23b2cc35043371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29D6BAFA11014B58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29d6bafa11014b58(regime);
                    bencher.iter(|| rust_29d6bafa11014b58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29D6BAFA11014B58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29d6bafa11014b58(regime);
                    bencher.iter(|| reference_29d6bafa11014b58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAE9612506FD8A93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eae9612506fd8a93(regime);
                    bencher.iter(|| rust_eae9612506fd8a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAE9612506FD8A93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eae9612506fd8a93(regime);
                    bencher.iter(|| reference_eae9612506fd8a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_134CB28B745A93F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_134cb28b745a93f3(regime);
                    bencher.iter(|| rust_134cb28b745a93f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_134CB28B745A93F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_134cb28b745a93f3(regime);
                    bencher.iter(|| reference_134cb28b745a93f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04A293F5CB238567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04a293f5cb238567(regime);
                    bencher.iter(|| rust_04a293f5cb238567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04A293F5CB238567.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04a293f5cb238567(regime);
                    bencher.iter(|| reference_04a293f5cb238567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCEA743E7A0A8A03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcea743e7a0a8a03(regime);
                    bencher.iter(|| rust_fcea743e7a0a8a03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCEA743E7A0A8A03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcea743e7a0a8a03(regime);
                    bencher.iter(|| reference_fcea743e7a0a8a03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_982ABE3CED31A469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_982abe3ced31a469(regime);
                    bencher.iter(|| rust_982abe3ced31a469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_982ABE3CED31A469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_982abe3ced31a469(regime);
                    bencher.iter(|| reference_982abe3ced31a469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5378FEB02399653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5378feb02399653(regime);
                    bencher.iter(|| rust_d5378feb02399653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5378FEB02399653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5378feb02399653(regime);
                    bencher.iter(|| reference_d5378feb02399653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADD9A269B274B9A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_add9a269b274b9a3(regime);
                    bencher.iter(|| rust_add9a269b274b9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADD9A269B274B9A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_add9a269b274b9a3(regime);
                    bencher.iter(|| reference_add9a269b274b9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FD809F93D581BAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fd809f93d581baa(regime);
                    bencher.iter(|| rust_3fd809f93d581baa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FD809F93D581BAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fd809f93d581baa(regime);
                    bencher.iter(|| reference_3fd809f93d581baa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_612C3770AA230A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_612c3770aa230a87(regime);
                    bencher.iter(|| rust_612c3770aa230a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_612C3770AA230A87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_612c3770aa230a87(regime);
                    bencher.iter(|| reference_612c3770aa230a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78652B1F8975B75C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78652b1f8975b75c(regime);
                    bencher.iter(|| rust_78652b1f8975b75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78652B1F8975B75C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78652b1f8975b75c(regime);
                    bencher.iter(|| reference_78652b1f8975b75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_488211E675E6DA2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_488211e675e6da2f(regime);
                    bencher.iter(|| rust_488211e675e6da2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_488211E675E6DA2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_488211e675e6da2f(regime);
                    bencher.iter(|| reference_488211e675e6da2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9901B3CC56EE86D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9901b3cc56ee86d(regime);
                    bencher.iter(|| rust_f9901b3cc56ee86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9901B3CC56EE86D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9901b3cc56ee86d(regime);
                    bencher.iter(|| reference_f9901b3cc56ee86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A13FB01157BD86C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a13fb01157bd86c4(regime);
                    bencher.iter(|| rust_a13fb01157bd86c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A13FB01157BD86C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a13fb01157bd86c4(regime);
                    bencher.iter(|| reference_a13fb01157bd86c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40BD0421E6494EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40bd0421e6494eb7(regime);
                    bencher.iter(|| rust_40bd0421e6494eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40BD0421E6494EB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40bd0421e6494eb7(regime);
                    bencher.iter(|| reference_40bd0421e6494eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA93102837455DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba93102837455df6(regime);
                    bencher.iter(|| rust_ba93102837455df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA93102837455DF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba93102837455df6(regime);
                    bencher.iter(|| reference_ba93102837455df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E23BF601AC7253FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e23bf601ac7253fb(regime);
                    bencher.iter(|| rust_e23bf601ac7253fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E23BF601AC7253FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e23bf601ac7253fb(regime);
                    bencher.iter(|| reference_e23bf601ac7253fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5B77EA1DA66B6A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5b77ea1da66b6a7(regime);
                    bencher.iter(|| rust_e5b77ea1da66b6a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5B77EA1DA66B6A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5b77ea1da66b6a7(regime);
                    bencher.iter(|| reference_e5b77ea1da66b6a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6E089B97D9192B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6e089b97d9192b8(regime);
                    bencher.iter(|| rust_e6e089b97d9192b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6E089B97D9192B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6e089b97d9192b8(regime);
                    bencher.iter(|| reference_e6e089b97d9192b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A770E70BA0306E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a770e70ba0306e3(regime);
                    bencher.iter(|| rust_0a770e70ba0306e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A770E70BA0306E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a770e70ba0306e3(regime);
                    bencher.iter(|| reference_0a770e70ba0306e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31A3C218F99BA526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31a3c218f99ba526(regime);
                    bencher.iter(|| rust_31a3c218f99ba526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31A3C218F99BA526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31a3c218f99ba526(regime);
                    bencher.iter(|| reference_31a3c218f99ba526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DADCD77B883D5C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dadcd77b883d5c9(regime);
                    bencher.iter(|| rust_8dadcd77b883d5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DADCD77B883D5C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dadcd77b883d5c9(regime);
                    bencher.iter(|| reference_8dadcd77b883d5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EEDCFAA42FA85C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1eedcfaa42fa85c5(regime);
                    bencher.iter(|| rust_1eedcfaa42fa85c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EEDCFAA42FA85C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eedcfaa42fa85c5(regime);
                    bencher.iter(|| reference_1eedcfaa42fa85c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70C829444E66C4EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70c829444e66c4ec(regime);
                    bencher.iter(|| rust_70c829444e66c4ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70C829444E66C4EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70c829444e66c4ec(regime);
                    bencher.iter(|| reference_70c829444e66c4ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3873FF3557462216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3873ff3557462216(regime);
                    bencher.iter(|| rust_3873ff3557462216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3873FF3557462216.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3873ff3557462216(regime);
                    bencher.iter(|| reference_3873ff3557462216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A380FA12EF962366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a380fa12ef962366(regime);
                    bencher.iter(|| rust_a380fa12ef962366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A380FA12EF962366.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a380fa12ef962366(regime);
                    bencher.iter(|| reference_a380fa12ef962366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79A80971CFC654F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79a80971cfc654f8(regime);
                    bencher.iter(|| rust_79a80971cfc654f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79A80971CFC654F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79a80971cfc654f8(regime);
                    bencher.iter(|| reference_79a80971cfc654f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81D8265CACD42CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81d8265cacd42cf7(regime);
                    bencher.iter(|| rust_81d8265cacd42cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81D8265CACD42CF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81d8265cacd42cf7(regime);
                    bencher.iter(|| reference_81d8265cacd42cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04FC8E6A5DC8069B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04fc8e6a5dc8069b(regime);
                    bencher.iter(|| rust_04fc8e6a5dc8069b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04FC8E6A5DC8069B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04fc8e6a5dc8069b(regime);
                    bencher.iter(|| reference_04fc8e6a5dc8069b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_289CEC88DC3806B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_289cec88dc3806b9(regime);
                    bencher.iter(|| rust_289cec88dc3806b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_289CEC88DC3806B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_289cec88dc3806b9(regime);
                    bencher.iter(|| reference_289cec88dc3806b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_524EE9EAEC028BF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_524ee9eaec028bf8(regime);
                    bencher.iter(|| rust_524ee9eaec028bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_524EE9EAEC028BF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_524ee9eaec028bf8(regime);
                    bencher.iter(|| reference_524ee9eaec028bf8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CD23B2CC35043371 , REFERENCE_CD23B2CC35043371 , RUST_29D6BAFA11014B58 , REFERENCE_29D6BAFA11014B58 , RUST_EAE9612506FD8A93 , REFERENCE_EAE9612506FD8A93 , RUST_134CB28B745A93F3 , REFERENCE_134CB28B745A93F3 , RUST_04A293F5CB238567 , REFERENCE_04A293F5CB238567 , RUST_FCEA743E7A0A8A03 , REFERENCE_FCEA743E7A0A8A03 , RUST_982ABE3CED31A469 , REFERENCE_982ABE3CED31A469 , RUST_D5378FEB02399653 , REFERENCE_D5378FEB02399653 , RUST_ADD9A269B274B9A3 , REFERENCE_ADD9A269B274B9A3 , RUST_3FD809F93D581BAA , REFERENCE_3FD809F93D581BAA , RUST_612C3770AA230A87 , REFERENCE_612C3770AA230A87 , RUST_78652B1F8975B75C , REFERENCE_78652B1F8975B75C , RUST_488211E675E6DA2F , REFERENCE_488211E675E6DA2F , RUST_F9901B3CC56EE86D , REFERENCE_F9901B3CC56EE86D , RUST_A13FB01157BD86C4 , REFERENCE_A13FB01157BD86C4 , RUST_40BD0421E6494EB7 , REFERENCE_40BD0421E6494EB7 , RUST_BA93102837455DF6 , REFERENCE_BA93102837455DF6 , RUST_E23BF601AC7253FB , REFERENCE_E23BF601AC7253FB , RUST_E5B77EA1DA66B6A7 , REFERENCE_E5B77EA1DA66B6A7 , RUST_E6E089B97D9192B8 , REFERENCE_E6E089B97D9192B8 , RUST_0A770E70BA0306E3 , REFERENCE_0A770E70BA0306E3 , RUST_31A3C218F99BA526 , REFERENCE_31A3C218F99BA526 , RUST_8DADCD77B883D5C9 , REFERENCE_8DADCD77B883D5C9 , RUST_1EEDCFAA42FA85C5 , REFERENCE_1EEDCFAA42FA85C5 , RUST_70C829444E66C4EC , REFERENCE_70C829444E66C4EC , RUST_3873FF3557462216 , REFERENCE_3873FF3557462216 , RUST_A380FA12EF962366 , REFERENCE_A380FA12EF962366 , RUST_79A80971CFC654F8 , REFERENCE_79A80971CFC654F8 , RUST_81D8265CACD42CF7 , REFERENCE_81D8265CACD42CF7 , RUST_04FC8E6A5DC8069B , REFERENCE_04FC8E6A5DC8069B , RUST_289CEC88DC3806B9 , REFERENCE_289CEC88DC3806B9 , RUST_524EE9EAEC028BF8 , REFERENCE_524EE9EAEC028BF8] , } , } ,);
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
