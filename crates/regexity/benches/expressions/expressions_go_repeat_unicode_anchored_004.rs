//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^\\s*(\\w+):\\s*(.+)$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*(\\w+):\\s*(.+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[^a-z0-9A-Z]*", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[^a-z0-9A-Z]*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[\\d \\w\\+\\-=\\.:\\/@]*$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[\\d \\w\\+\\-=\\.:\\/@]*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\d \\w\\+\\-=\\.:/@]*$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\d \\w\\+\\-=\\.:/@]*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\s*\\d+\\s*-\\s*\\d+\\s*$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\s*\\d+\\s*-\\s*\\d+\\s*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[^#]*[#]+[^#]*$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[^#]*[#]+[^#]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\s*.*\\s+from\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\s*.*\\s+from\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\s*.*\\s+from\\s+all\\s+fwmark\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^\\s*.*\\s+from\\s+all\\s+fwmark\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\s*:?-{3,}:?\\s*$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\s*:?-{3,}:?\\s*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^\\s*#?\\s*data_format\\s*=\\s*\"(.*)\"\\s*$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^\\s*#?\\s*data_format\\s*=\\s*\"(.*)\"\\s*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^.*/transactions/(.*)$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^.*/transactions/(.*)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\s*\\[", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\s*\\[", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\s*\\#", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\s*\\#", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^.*\\._Ctype_char$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^.*\\._Ctype_char$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^.*\\._Ctype_unsignedchar$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^.*\\._Ctype_unsignedchar$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^.*\\._Ctype_uint8_t$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^.*\\._Ctype_uint8_t$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\s*-\\s+(.+)$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\s*-\\s+(.+)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*call\\s+\\S+", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*call\\s+\\S+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s*dlv\\s+\\S+", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*dlv\\s+\\S+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*DNAT\\s+\\S+\\s+--\\s+\\S+\\s+(\\S+)\\s+",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\s*DNAT\\s+\\S+\\s+--\\s+\\S+\\s+(\\S+)\\s+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*DNAT\\s+.*\\bto:(\\S+)\\s*$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*DNAT\\s+.*\\bto:(\\S+)\\s*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*SNAT\\s+.*\\s+", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*SNAT\\s+.*\\s+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\s*REDIRECT\\s+.*\\s+", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\s*REDIRECT\\s+.*\\s+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*import\\s+\"([^\"]+\\.proto)\"\\s*;\\s*$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*import\\s+\"([^\"]+\\.proto)\"\\s*;\\s*$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\s*pkts\\s+bytes\\s+target", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s*pkts\\s+bytes\\s+target", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s*exit\\s*;*\\s*$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s*exit\\s*;*\\s*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*\\$\\{\\{\\s*secrets\\.([A-Za-z_][A-Za-z0-9_]*)\\s*\\}\\}\\s*$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\s*\\$\\{\\{\\s*secrets\\.([A-Za-z_][A-Za-z0-9_]*)\\s*\\}\\}\\s*$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s*spawnAccount\\s*=\\s*(.*)$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s*spawnAccount\\s*=\\s*(.*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[~]*(.*)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[~]*(.*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?s)^(!)?([^:]+):(.*)$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?s)^(!)?([^:]+):(.*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(ssh://)?([^/:]*?)@[^@]+$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(ssh://)?([^/:]*?)@[^@]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?s)^(!)?(.)\\s*(.*)$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?s)^(!)?(.)\\s*(.*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16322usize,
        id: "2f32daae370a57ce",
        pattern: "^\\s*(\\w+):\\s*(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1285",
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
        index: 16637usize,
        id: "6f9c8e29740fd14d",
        pattern: "^[^a-z0-9A-Z]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-workflows/blob/bde5adf915fbc2600a49e6e864a699544fb91368/workflow/creator/creator.go#L74",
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
        index: 15777usize,
        id: "5fba82e65f182714",
        pattern: "^[\\d \\w\\+\\-=\\.:\\/@]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/databricks/cli/blob/bff4c7a1da7fa90c7e46c34c921a720af1bdd49a/libs/tags/aws.go#L24",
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
        index: 15778usize,
        id: "98153ed14f845200",
        pattern: "^[\\d \\w\\+\\-=\\.:/@]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/databricks/cli/blob/bff4c7a1da7fa90c7e46c34c921a720af1bdd49a/libs/tags/aws.go#L32",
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
        index: 12206usize,
        id: "72c7283bd696859e",
        pattern: "^\\s*\\d+\\s*-\\s*\\d+\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/serve/ftp/ftp.go",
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
        index: 11327usize,
        id: "6fd3f4f894261a7f",
        pattern: "^[^#]*[#]+[^#]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/chunker/chunker.go",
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
        index: 15829usize,
        id: "fdcdd9eab37ff8f5",
        pattern: "^\\s*.*\\s+from\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L734",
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
        index: 15830usize,
        id: "94494f85ca2d9258",
        pattern: "^\\s*.*\\s+from\\s+all\\s+fwmark\\s+(\\S+)\\s+lookup\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L772",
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
        index: 12131usize,
        id: "ccfe9488b3dd42ed",
        pattern: "^\\s*:?-{3,}:?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/internal/anchors.go",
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
        index: 12025usize,
        id: "055b73ec81764798",
        pattern: "^\\s*#?\\s*data_format\\s*=\\s*\"(.*)\"\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/custom_builder/packages.go",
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
        index: 10381usize,
        id: "b69d710d9f522869",
        pattern: "^.*/transactions/(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/vault/login_mfa.go",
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
        index: 16051usize,
        id: "7fbb55e85568e213",
        pattern: "^\\s*\\[",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trillium/parlay/blob/ea9f791e6dfbb80e6fad5ca769931a99cd4e1e36/tools/cli/internal/config/config.go#L180",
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
        index: 12181usize,
        id: "7fbb8de85569413b",
        pattern: "^\\s*\\#",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/clientupdate/clientupdate.go",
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
        index: 16670usize,
        id: "03ac98e37796b6de",
        pattern: "^.*\\._Ctype_char$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/thandayuthapani/carbon-sched/blob/25b194cbaf4b514f3ef0b134227628f43ce8bb18/pkg/mod/github.com/davecgh/go-spew@v1.1.1/spew/dump.go#L38",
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
        index: 16671usize,
        id: "c6557a0522e84e4f",
        pattern: "^.*\\._Ctype_unsignedchar$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/thandayuthapani/carbon-sched/blob/25b194cbaf4b514f3ef0b134227628f43ce8bb18/pkg/mod/github.com/davecgh/go-spew@v1.1.1/spew/dump.go#L43",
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
        index: 16672usize,
        id: "f42265b3defe1e7f",
        pattern: "^.*\\._Ctype_uint8_t$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/thandayuthapani/carbon-sched/blob/25b194cbaf4b514f3ef0b134227628f43ce8bb18/pkg/mod/github.com/davecgh/go-spew@v1.1.1/spew/dump.go#L47",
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
        index: 15924usize,
        id: "d9f78ff7c09e6f61",
        pattern: "^\\s*-\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vtmocanu/uzi/blob/303ff68dfd708a66a5416d6400da6542b9410b51/api/internal/agentsource/parser.go#L137",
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
        index: 12218usize,
        id: "56971f12730a729e",
        pattern: "^\\s*call\\s+\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/service/dap/server.go",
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
        index: 12225usize,
        id: "f7b7e45a205b6e2c",
        pattern: "^\\s*dlv\\s+\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/service/dap/server.go",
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
        index: 15838usize,
        id: "1d9e24182cee98c2",
        pattern: "^\\s*DNAT\\s+\\S+\\s+--\\s+\\S+\\s+(\\S+)\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2588",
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
        index: 15828usize,
        id: "7ce7d3e5076d8de2",
        pattern: "^\\s*DNAT\\s+.*\\bto:(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L536",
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
        index: 15836usize,
        id: "a1c4080ea9b61aea",
        pattern: "^\\s*SNAT\\s+.*\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2401",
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
        index: 15837usize,
        id: "de78241f96c74526",
        pattern: "^\\s*REDIRECT\\s+.*\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2505",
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
        index: 12238usize,
        id: "02cdbd11e5dacc9c",
        pattern: "^\\s*import\\s+\"([^\"]+\\.proto)\"\\s*;\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/cmd/tools/getproto/main.go",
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
        index: 12243usize,
        id: "26e8b2cc2681f112",
        pattern: "^\\s*pkts\\s+bytes\\s+target",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/iptables/iptables.go",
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
        index: 12227usize,
        id: "734763a45e1fd1e1",
        pattern: "^\\s*exit\\s*;*\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/console/console.go",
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
        index: 12182usize,
        id: "075a8db586eca0f3",
        pattern: "^\\s*\\$\\{\\{\\s*secrets\\.([A-Za-z_][A-Za-z0-9_]*)\\s*\\}\\}\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/actions/jobparser/workflow_call.go",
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
        index: 16050usize,
        id: "01869a046aff961e",
        pattern: "^\\s*spawnAccount\\s*=\\s*(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trillium/parlay/blob/ea9f791e6dfbb80e6fad5ca769931a99cd4e1e36/tools/cli/internal/config/config.go#L176",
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
        index: 11689usize,
        id: "bff03924ae7b6310",
        pattern: "^[~]*(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/serializers/graphite/graphite.go",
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
        index: 15635usize,
        id: "b3f4159f60b21154",
        pattern: "(?s)^(!)?([^:]+):(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/netdata/netdata/blob/de17e777ef0e2c4de548782d6b7d6cee1850c4a5/src/go/pkg/matcher/matcher.go#L47",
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
        index: 10258usize,
        id: "d59b69b9fc02e055",
        pattern: "^(ssh://)?([^/:]*?)@[^@]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/git.go",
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
        index: 15634usize,
        id: "3c746c6f775ea178",
        pattern: "(?s)^(!)?(.)\\s*(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/netdata/netdata/blob/de17e777ef0e2c4de548782d6b7d6cee1850c4a5/src/go/pkg/matcher/matcher.go#L46",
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
    fn setup_rust_2f32daae370a57ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F32DAAE370A57CE, GROUP_NAME, "count_rust_s_w_s_2f32daae370a57ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f32daae370a57ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f32daae370a57ce)]
    fn rust_2f32daae370a57ce(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f32daae370a57ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f32daae370a57ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F32DAAE370A57CE,
        GROUP_NAME,
        "count_rust_s_w_s_2f32daae370a57ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f32daae370a57ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f32daae370a57ce)]
    fn reference_2f32daae370a57ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f32daae370a57ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f9c8e29740fd14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F9C8E29740FD14D,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_6f9c8e29740fd14d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f9c8e29740fd14d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f9c8e29740fd14d)]
    fn rust_6f9c8e29740fd14d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f9c8e29740fd14d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f9c8e29740fd14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F9C8E29740FD14D,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_6f9c8e29740fd14d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f9c8e29740fd14d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f9c8e29740fd14d)]
    fn reference_6f9c8e29740fd14d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f9c8e29740fd14d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fba82e65f182714(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5FBA82E65F182714, GROUP_NAME, "count_rust_d_w_5fba82e65f182714")]
    #[bench::empty(args = (0usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fba82e65f182714)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fba82e65f182714)]
    fn rust_5fba82e65f182714(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fba82e65f182714"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fba82e65f182714(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FBA82E65F182714,
        GROUP_NAME,
        "count_rust_d_w_5fba82e65f182714"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fba82e65f182714)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fba82e65f182714)]
    fn reference_5fba82e65f182714(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fba82e65f182714"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98153ed14f845200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98153ED14F845200, GROUP_NAME, "count_rust_d_w_98153ed14f845200")]
    #[bench::empty(args = (0usize), setup = setup_rust_98153ed14f845200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98153ed14f845200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98153ed14f845200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98153ed14f845200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98153ed14f845200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98153ed14f845200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98153ed14f845200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98153ed14f845200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98153ed14f845200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98153ed14f845200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98153ed14f845200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98153ed14f845200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98153ed14f845200)]
    fn rust_98153ed14f845200(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98153ed14f845200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98153ed14f845200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98153ED14F845200,
        GROUP_NAME,
        "count_rust_d_w_98153ed14f845200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98153ed14f845200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98153ed14f845200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98153ed14f845200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98153ed14f845200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98153ed14f845200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98153ed14f845200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98153ed14f845200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98153ed14f845200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98153ed14f845200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98153ed14f845200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98153ed14f845200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98153ed14f845200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98153ed14f845200)]
    fn reference_98153ed14f845200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98153ed14f845200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72c7283bd696859e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72C7283BD696859E,
        GROUP_NAME,
        "count_rust_s_d_s_s_72c7283bd696859e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72c7283bd696859e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72c7283bd696859e)]
    fn rust_72c7283bd696859e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72c7283bd696859e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72c7283bd696859e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72C7283BD696859E,
        GROUP_NAME,
        "count_rust_s_d_s_s_72c7283bd696859e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72c7283bd696859e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72c7283bd696859e)]
    fn reference_72c7283bd696859e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72c7283bd696859e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fd3f4f894261a7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FD3F4F894261A7F,
        GROUP_NAME,
        "count_rust_pattern_6fd3f4f894261a7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fd3f4f894261a7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fd3f4f894261a7f)]
    fn rust_6fd3f4f894261a7f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fd3f4f894261a7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fd3f4f894261a7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FD3F4F894261A7F,
        GROUP_NAME,
        "count_rust_pattern_6fd3f4f894261a7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fd3f4f894261a7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fd3f4f894261a7f)]
    fn reference_6fd3f4f894261a7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fd3f4f894261a7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdcdd9eab37ff8f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDCDD9EAB37FF8F5,
        GROUP_NAME,
        "count_rust_s_s_from_s_fdcdd9eab37ff8f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdcdd9eab37ff8f5)]
    fn rust_fdcdd9eab37ff8f5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdcdd9eab37ff8f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdcdd9eab37ff8f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDCDD9EAB37FF8F5,
        GROUP_NAME,
        "count_rust_s_s_from_s_fdcdd9eab37ff8f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdcdd9eab37ff8f5)]
    fn reference_fdcdd9eab37ff8f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdcdd9eab37ff8f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94494f85ca2d9258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94494F85CA2D9258,
        GROUP_NAME,
        "count_rust_s_s_from_s_94494f85ca2d9258"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94494f85ca2d9258)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94494f85ca2d9258)]
    fn rust_94494f85ca2d9258(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94494f85ca2d9258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94494f85ca2d9258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94494F85CA2D9258,
        GROUP_NAME,
        "count_rust_s_s_from_s_94494f85ca2d9258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94494f85ca2d9258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94494f85ca2d9258)]
    fn reference_94494f85ca2d9258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94494f85ca2d9258"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccfe9488b3dd42ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCFE9488B3DD42ED, GROUP_NAME, "count_rust_s_3_s_ccfe9488b3dd42ed")]
    #[bench::empty(args = (0usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccfe9488b3dd42ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccfe9488b3dd42ed)]
    fn rust_ccfe9488b3dd42ed(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccfe9488b3dd42ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccfe9488b3dd42ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCFE9488B3DD42ED,
        GROUP_NAME,
        "count_rust_s_3_s_ccfe9488b3dd42ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccfe9488b3dd42ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccfe9488b3dd42ed)]
    fn reference_ccfe9488b3dd42ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccfe9488b3dd42ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_055b73ec81764798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_055B73EC81764798,
        GROUP_NAME,
        "count_rust_s_s_data_format_055b73ec81764798"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_055b73ec81764798)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_055b73ec81764798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_055b73ec81764798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_055b73ec81764798)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_055b73ec81764798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_055b73ec81764798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_055b73ec81764798)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_055b73ec81764798)]
    #[bench::space_run(args = (8usize), setup = setup_rust_055b73ec81764798)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_055b73ec81764798)]
    #[bench::alternating(args = (10usize), setup = setup_rust_055b73ec81764798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_055b73ec81764798)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_055b73ec81764798)]
    fn rust_055b73ec81764798(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_055b73ec81764798"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_055b73ec81764798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_055B73EC81764798,
        GROUP_NAME,
        "count_rust_s_s_data_format_055b73ec81764798"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_055b73ec81764798)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_055b73ec81764798)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_055b73ec81764798)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_055b73ec81764798)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_055b73ec81764798)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_055b73ec81764798)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_055b73ec81764798)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_055b73ec81764798)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_055b73ec81764798)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_055b73ec81764798)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_055b73ec81764798)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_055b73ec81764798)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_055b73ec81764798)]
    fn reference_055b73ec81764798(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_055b73ec81764798"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b69d710d9f522869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B69D710D9F522869,
        GROUP_NAME,
        "count_rust_transactions_b69d710d9f522869"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b69d710d9f522869)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b69d710d9f522869)]
    fn rust_b69d710d9f522869(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b69d710d9f522869"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b69d710d9f522869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B69D710D9F522869,
        GROUP_NAME,
        "count_rust_transactions_b69d710d9f522869"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b69d710d9f522869)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b69d710d9f522869)]
    fn reference_b69d710d9f522869(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b69d710d9f522869"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb55e85568e213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB55E85568E213, GROUP_NAME, "count_rust_s_7fbb55e85568e213")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb55e85568e213)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb55e85568e213)]
    fn rust_7fbb55e85568e213(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb55e85568e213"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb55e85568e213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB55E85568E213,
        GROUP_NAME,
        "count_rust_s_7fbb55e85568e213"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb55e85568e213)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb55e85568e213)]
    fn reference_7fbb55e85568e213(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb55e85568e213"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb8de85569413b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB8DE85569413B, GROUP_NAME, "count_rust_s_7fbb8de85569413b")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb8de85569413b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb8de85569413b)]
    fn rust_7fbb8de85569413b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb8de85569413b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb8de85569413b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB8DE85569413B,
        GROUP_NAME,
        "count_rust_s_7fbb8de85569413b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb8de85569413b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb8de85569413b)]
    fn reference_7fbb8de85569413b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb8de85569413b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03ac98e37796b6de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03AC98E37796B6DE,
        GROUP_NAME,
        "count_rust_ctype_char_03ac98e37796b6de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03ac98e37796b6de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03ac98e37796b6de)]
    fn rust_03ac98e37796b6de(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03ac98e37796b6de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03ac98e37796b6de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AC98E37796B6DE,
        GROUP_NAME,
        "count_rust_ctype_char_03ac98e37796b6de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03ac98e37796b6de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03ac98e37796b6de)]
    fn reference_03ac98e37796b6de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03ac98e37796b6de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6557a0522e84e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6557A0522E84E4F,
        GROUP_NAME,
        "count_rust_ctype_unsignedchar_c6557a0522e84e4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6557a0522e84e4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6557a0522e84e4f)]
    fn rust_c6557a0522e84e4f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6557a0522e84e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6557a0522e84e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6557A0522E84E4F,
        GROUP_NAME,
        "count_rust_ctype_unsignedchar_c6557a0522e84e4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6557a0522e84e4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6557a0522e84e4f)]
    fn reference_c6557a0522e84e4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6557a0522e84e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f42265b3defe1e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F42265B3DEFE1E7F,
        GROUP_NAME,
        "count_rust_ctype_uint8_t_f42265b3defe1e7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f42265b3defe1e7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f42265b3defe1e7f)]
    fn rust_f42265b3defe1e7f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f42265b3defe1e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f42265b3defe1e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F42265B3DEFE1E7F,
        GROUP_NAME,
        "count_rust_ctype_uint8_t_f42265b3defe1e7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f42265b3defe1e7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f42265b3defe1e7f)]
    fn reference_f42265b3defe1e7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f42265b3defe1e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9f78ff7c09e6f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D9F78FF7C09E6F61, GROUP_NAME, "count_rust_s_s_d9f78ff7c09e6f61")]
    #[bench::empty(args = (0usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9f78ff7c09e6f61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9f78ff7c09e6f61)]
    fn rust_d9f78ff7c09e6f61(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9f78ff7c09e6f61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9f78ff7c09e6f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9F78FF7C09E6F61,
        GROUP_NAME,
        "count_rust_s_s_d9f78ff7c09e6f61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9f78ff7c09e6f61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9f78ff7c09e6f61)]
    fn reference_d9f78ff7c09e6f61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9f78ff7c09e6f61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56971f12730a729e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56971F12730A729E,
        GROUP_NAME,
        "count_rust_s_call_s_s_56971f12730a729e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56971f12730a729e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56971f12730a729e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56971f12730a729e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56971f12730a729e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56971f12730a729e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56971f12730a729e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56971f12730a729e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56971f12730a729e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56971f12730a729e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56971f12730a729e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56971f12730a729e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56971f12730a729e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56971f12730a729e)]
    fn rust_56971f12730a729e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56971f12730a729e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56971f12730a729e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56971F12730A729E,
        GROUP_NAME,
        "count_rust_s_call_s_s_56971f12730a729e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56971f12730a729e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56971f12730a729e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56971f12730a729e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56971f12730a729e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56971f12730a729e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56971f12730a729e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56971f12730a729e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56971f12730a729e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56971f12730a729e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56971f12730a729e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56971f12730a729e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56971f12730a729e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56971f12730a729e)]
    fn reference_56971f12730a729e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56971f12730a729e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b7e45a205b6e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B7E45A205B6E2C,
        GROUP_NAME,
        "count_rust_s_dlv_s_s_f7b7e45a205b6e2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b7e45a205b6e2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b7e45a205b6e2c)]
    fn rust_f7b7e45a205b6e2c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b7e45a205b6e2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b7e45a205b6e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B7E45A205B6E2C,
        GROUP_NAME,
        "count_rust_s_dlv_s_s_f7b7e45a205b6e2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b7e45a205b6e2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b7e45a205b6e2c)]
    fn reference_f7b7e45a205b6e2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b7e45a205b6e2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d9e24182cee98c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D9E24182CEE98C2,
        GROUP_NAME,
        "count_rust_s_dnat_s_s_1d9e24182cee98c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d9e24182cee98c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d9e24182cee98c2)]
    fn rust_1d9e24182cee98c2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d9e24182cee98c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d9e24182cee98c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D9E24182CEE98C2,
        GROUP_NAME,
        "count_rust_s_dnat_s_s_1d9e24182cee98c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d9e24182cee98c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d9e24182cee98c2)]
    fn reference_1d9e24182cee98c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d9e24182cee98c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ce7d3e5076d8de2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CE7D3E5076D8DE2,
        GROUP_NAME,
        "count_rust_s_dnat_s_bto_7ce7d3e5076d8de2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ce7d3e5076d8de2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ce7d3e5076d8de2)]
    fn rust_7ce7d3e5076d8de2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ce7d3e5076d8de2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ce7d3e5076d8de2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CE7D3E5076D8DE2,
        GROUP_NAME,
        "count_rust_s_dnat_s_bto_7ce7d3e5076d8de2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ce7d3e5076d8de2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ce7d3e5076d8de2)]
    fn reference_7ce7d3e5076d8de2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ce7d3e5076d8de2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1c4080ea9b61aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1C4080EA9B61AEA,
        GROUP_NAME,
        "count_rust_s_snat_s_s_a1c4080ea9b61aea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1c4080ea9b61aea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1c4080ea9b61aea)]
    fn rust_a1c4080ea9b61aea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1c4080ea9b61aea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1c4080ea9b61aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1C4080EA9B61AEA,
        GROUP_NAME,
        "count_rust_s_snat_s_s_a1c4080ea9b61aea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1c4080ea9b61aea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1c4080ea9b61aea)]
    fn reference_a1c4080ea9b61aea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1c4080ea9b61aea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de78241f96c74526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE78241F96C74526,
        GROUP_NAME,
        "count_rust_s_redirect_s_s_de78241f96c74526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de78241f96c74526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de78241f96c74526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de78241f96c74526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de78241f96c74526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de78241f96c74526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de78241f96c74526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de78241f96c74526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de78241f96c74526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de78241f96c74526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de78241f96c74526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de78241f96c74526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de78241f96c74526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de78241f96c74526)]
    fn rust_de78241f96c74526(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de78241f96c74526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de78241f96c74526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE78241F96C74526,
        GROUP_NAME,
        "count_rust_s_redirect_s_s_de78241f96c74526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de78241f96c74526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de78241f96c74526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de78241f96c74526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de78241f96c74526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de78241f96c74526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de78241f96c74526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de78241f96c74526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de78241f96c74526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de78241f96c74526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de78241f96c74526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de78241f96c74526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de78241f96c74526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de78241f96c74526)]
    fn reference_de78241f96c74526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de78241f96c74526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02cdbd11e5dacc9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02CDBD11E5DACC9C,
        GROUP_NAME,
        "count_rust_s_import_s_proto_02cdbd11e5dacc9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02cdbd11e5dacc9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02cdbd11e5dacc9c)]
    fn rust_02cdbd11e5dacc9c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02cdbd11e5dacc9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02cdbd11e5dacc9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02CDBD11E5DACC9C,
        GROUP_NAME,
        "count_rust_s_import_s_proto_02cdbd11e5dacc9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02cdbd11e5dacc9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02cdbd11e5dacc9c)]
    fn reference_02cdbd11e5dacc9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02cdbd11e5dacc9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26e8b2cc2681f112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26E8B2CC2681F112,
        GROUP_NAME,
        "count_rust_s_pkts_s_bytes_26e8b2cc2681f112"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26e8b2cc2681f112)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26e8b2cc2681f112)]
    fn rust_26e8b2cc2681f112(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26e8b2cc2681f112"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26e8b2cc2681f112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26E8B2CC2681F112,
        GROUP_NAME,
        "count_rust_s_pkts_s_bytes_26e8b2cc2681f112"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26e8b2cc2681f112)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26e8b2cc2681f112)]
    fn reference_26e8b2cc2681f112(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26e8b2cc2681f112"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_734763a45e1fd1e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_734763A45E1FD1E1,
        GROUP_NAME,
        "count_rust_s_exit_s_s_734763a45e1fd1e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_734763a45e1fd1e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_734763a45e1fd1e1)]
    fn rust_734763a45e1fd1e1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_734763a45e1fd1e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_734763a45e1fd1e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_734763A45E1FD1E1,
        GROUP_NAME,
        "count_rust_s_exit_s_s_734763a45e1fd1e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_734763a45e1fd1e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_734763a45e1fd1e1)]
    fn reference_734763a45e1fd1e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_734763a45e1fd1e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_075a8db586eca0f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_075A8DB586ECA0F3,
        GROUP_NAME,
        "count_rust_s_s_secrets_a_075a8db586eca0f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_075a8db586eca0f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_075a8db586eca0f3)]
    fn rust_075a8db586eca0f3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_075a8db586eca0f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075a8db586eca0f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075A8DB586ECA0F3,
        GROUP_NAME,
        "count_rust_s_s_secrets_a_075a8db586eca0f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075a8db586eca0f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075a8db586eca0f3)]
    fn reference_075a8db586eca0f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075a8db586eca0f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01869a046aff961e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01869A046AFF961E,
        GROUP_NAME,
        "count_rust_s_spawnaccount_s_s_01869a046aff961e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01869a046aff961e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01869a046aff961e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01869a046aff961e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01869a046aff961e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01869a046aff961e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01869a046aff961e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01869a046aff961e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01869a046aff961e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01869a046aff961e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01869a046aff961e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01869a046aff961e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01869a046aff961e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01869a046aff961e)]
    fn rust_01869a046aff961e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01869a046aff961e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01869a046aff961e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01869A046AFF961E,
        GROUP_NAME,
        "count_rust_s_spawnaccount_s_s_01869a046aff961e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01869a046aff961e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01869a046aff961e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01869a046aff961e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01869a046aff961e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01869a046aff961e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01869a046aff961e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01869a046aff961e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01869a046aff961e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01869a046aff961e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01869a046aff961e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01869a046aff961e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01869a046aff961e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01869a046aff961e)]
    fn reference_01869a046aff961e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01869a046aff961e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bff03924ae7b6310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFF03924AE7B6310,
        GROUP_NAME,
        "count_rust_pattern_bff03924ae7b6310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bff03924ae7b6310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bff03924ae7b6310)]
    fn rust_bff03924ae7b6310(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bff03924ae7b6310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bff03924ae7b6310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFF03924AE7B6310,
        GROUP_NAME,
        "count_rust_pattern_bff03924ae7b6310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bff03924ae7b6310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bff03924ae7b6310)]
    fn reference_bff03924ae7b6310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bff03924ae7b6310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3f4159f60b21154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B3F4159F60B21154, GROUP_NAME, "count_rust_s_b3f4159f60b21154")]
    #[bench::empty(args = (0usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3f4159f60b21154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3f4159f60b21154)]
    fn rust_b3f4159f60b21154(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3f4159f60b21154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3f4159f60b21154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3F4159F60B21154,
        GROUP_NAME,
        "count_rust_s_b3f4159f60b21154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3f4159f60b21154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3f4159f60b21154)]
    fn reference_b3f4159f60b21154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3f4159f60b21154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d59b69b9fc02e055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D59B69B9FC02E055, GROUP_NAME, "count_rust_ssh_d59b69b9fc02e055")]
    #[bench::empty(args = (0usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d59b69b9fc02e055)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d59b69b9fc02e055)]
    fn rust_d59b69b9fc02e055(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d59b69b9fc02e055"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d59b69b9fc02e055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D59B69B9FC02E055,
        GROUP_NAME,
        "count_rust_ssh_d59b69b9fc02e055"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d59b69b9fc02e055)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d59b69b9fc02e055)]
    fn reference_d59b69b9fc02e055(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d59b69b9fc02e055"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c746c6f775ea178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C746C6F775EA178, GROUP_NAME, "count_rust_s_s_3c746c6f775ea178")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c746c6f775ea178)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c746c6f775ea178)]
    fn rust_3c746c6f775ea178(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c746c6f775ea178"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c746c6f775ea178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C746C6F775EA178,
        GROUP_NAME,
        "count_rust_s_s_3c746c6f775ea178"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c746c6f775ea178)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c746c6f775ea178)]
    fn reference_3c746c6f775ea178(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c746c6f775ea178"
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
                criterion::BenchmarkId::new(RUST_2F32DAAE370A57CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f32daae370a57ce(regime);
                    bencher.iter(|| rust_2f32daae370a57ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F32DAAE370A57CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f32daae370a57ce(regime);
                    bencher.iter(|| reference_2f32daae370a57ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F9C8E29740FD14D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f9c8e29740fd14d(regime);
                    bencher.iter(|| rust_6f9c8e29740fd14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F9C8E29740FD14D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f9c8e29740fd14d(regime);
                    bencher.iter(|| reference_6f9c8e29740fd14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FBA82E65F182714.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fba82e65f182714(regime);
                    bencher.iter(|| rust_5fba82e65f182714(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FBA82E65F182714.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fba82e65f182714(regime);
                    bencher.iter(|| reference_5fba82e65f182714(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98153ED14F845200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98153ed14f845200(regime);
                    bencher.iter(|| rust_98153ed14f845200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98153ED14F845200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98153ed14f845200(regime);
                    bencher.iter(|| reference_98153ed14f845200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72C7283BD696859E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72c7283bd696859e(regime);
                    bencher.iter(|| rust_72c7283bd696859e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72C7283BD696859E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72c7283bd696859e(regime);
                    bencher.iter(|| reference_72c7283bd696859e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FD3F4F894261A7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fd3f4f894261a7f(regime);
                    bencher.iter(|| rust_6fd3f4f894261a7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FD3F4F894261A7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fd3f4f894261a7f(regime);
                    bencher.iter(|| reference_6fd3f4f894261a7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDCDD9EAB37FF8F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdcdd9eab37ff8f5(regime);
                    bencher.iter(|| rust_fdcdd9eab37ff8f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDCDD9EAB37FF8F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdcdd9eab37ff8f5(regime);
                    bencher.iter(|| reference_fdcdd9eab37ff8f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94494F85CA2D9258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94494f85ca2d9258(regime);
                    bencher.iter(|| rust_94494f85ca2d9258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94494F85CA2D9258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94494f85ca2d9258(regime);
                    bencher.iter(|| reference_94494f85ca2d9258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCFE9488B3DD42ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccfe9488b3dd42ed(regime);
                    bencher.iter(|| rust_ccfe9488b3dd42ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCFE9488B3DD42ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccfe9488b3dd42ed(regime);
                    bencher.iter(|| reference_ccfe9488b3dd42ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_055B73EC81764798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_055b73ec81764798(regime);
                    bencher.iter(|| rust_055b73ec81764798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_055B73EC81764798.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_055b73ec81764798(regime);
                    bencher.iter(|| reference_055b73ec81764798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B69D710D9F522869.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b69d710d9f522869(regime);
                    bencher.iter(|| rust_b69d710d9f522869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B69D710D9F522869.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b69d710d9f522869(regime);
                    bencher.iter(|| reference_b69d710d9f522869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB55E85568E213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb55e85568e213(regime);
                    bencher.iter(|| rust_7fbb55e85568e213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB55E85568E213.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb55e85568e213(regime);
                    bencher.iter(|| reference_7fbb55e85568e213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB8DE85569413B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb8de85569413b(regime);
                    bencher.iter(|| rust_7fbb8de85569413b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB8DE85569413B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb8de85569413b(regime);
                    bencher.iter(|| reference_7fbb8de85569413b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03AC98E37796B6DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03ac98e37796b6de(regime);
                    bencher.iter(|| rust_03ac98e37796b6de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AC98E37796B6DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03ac98e37796b6de(regime);
                    bencher.iter(|| reference_03ac98e37796b6de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6557A0522E84E4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6557a0522e84e4f(regime);
                    bencher.iter(|| rust_c6557a0522e84e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6557A0522E84E4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6557a0522e84e4f(regime);
                    bencher.iter(|| reference_c6557a0522e84e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F42265B3DEFE1E7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f42265b3defe1e7f(regime);
                    bencher.iter(|| rust_f42265b3defe1e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F42265B3DEFE1E7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f42265b3defe1e7f(regime);
                    bencher.iter(|| reference_f42265b3defe1e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9F78FF7C09E6F61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9f78ff7c09e6f61(regime);
                    bencher.iter(|| rust_d9f78ff7c09e6f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9F78FF7C09E6F61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9f78ff7c09e6f61(regime);
                    bencher.iter(|| reference_d9f78ff7c09e6f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56971F12730A729E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56971f12730a729e(regime);
                    bencher.iter(|| rust_56971f12730a729e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56971F12730A729E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56971f12730a729e(regime);
                    bencher.iter(|| reference_56971f12730a729e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B7E45A205B6E2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b7e45a205b6e2c(regime);
                    bencher.iter(|| rust_f7b7e45a205b6e2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B7E45A205B6E2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b7e45a205b6e2c(regime);
                    bencher.iter(|| reference_f7b7e45a205b6e2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D9E24182CEE98C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d9e24182cee98c2(regime);
                    bencher.iter(|| rust_1d9e24182cee98c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D9E24182CEE98C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d9e24182cee98c2(regime);
                    bencher.iter(|| reference_1d9e24182cee98c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CE7D3E5076D8DE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ce7d3e5076d8de2(regime);
                    bencher.iter(|| rust_7ce7d3e5076d8de2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CE7D3E5076D8DE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ce7d3e5076d8de2(regime);
                    bencher.iter(|| reference_7ce7d3e5076d8de2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1C4080EA9B61AEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1c4080ea9b61aea(regime);
                    bencher.iter(|| rust_a1c4080ea9b61aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1C4080EA9B61AEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1c4080ea9b61aea(regime);
                    bencher.iter(|| reference_a1c4080ea9b61aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE78241F96C74526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de78241f96c74526(regime);
                    bencher.iter(|| rust_de78241f96c74526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE78241F96C74526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de78241f96c74526(regime);
                    bencher.iter(|| reference_de78241f96c74526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02CDBD11E5DACC9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02cdbd11e5dacc9c(regime);
                    bencher.iter(|| rust_02cdbd11e5dacc9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02CDBD11E5DACC9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02cdbd11e5dacc9c(regime);
                    bencher.iter(|| reference_02cdbd11e5dacc9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26E8B2CC2681F112.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26e8b2cc2681f112(regime);
                    bencher.iter(|| rust_26e8b2cc2681f112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26E8B2CC2681F112.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26e8b2cc2681f112(regime);
                    bencher.iter(|| reference_26e8b2cc2681f112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_734763A45E1FD1E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_734763a45e1fd1e1(regime);
                    bencher.iter(|| rust_734763a45e1fd1e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_734763A45E1FD1E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_734763a45e1fd1e1(regime);
                    bencher.iter(|| reference_734763a45e1fd1e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_075A8DB586ECA0F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_075a8db586eca0f3(regime);
                    bencher.iter(|| rust_075a8db586eca0f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075A8DB586ECA0F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075a8db586eca0f3(regime);
                    bencher.iter(|| reference_075a8db586eca0f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01869A046AFF961E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01869a046aff961e(regime);
                    bencher.iter(|| rust_01869a046aff961e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01869A046AFF961E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01869a046aff961e(regime);
                    bencher.iter(|| reference_01869a046aff961e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFF03924AE7B6310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bff03924ae7b6310(regime);
                    bencher.iter(|| rust_bff03924ae7b6310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFF03924AE7B6310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bff03924ae7b6310(regime);
                    bencher.iter(|| reference_bff03924ae7b6310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3F4159F60B21154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3f4159f60b21154(regime);
                    bencher.iter(|| rust_b3f4159f60b21154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3F4159F60B21154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3f4159f60b21154(regime);
                    bencher.iter(|| reference_b3f4159f60b21154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D59B69B9FC02E055.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d59b69b9fc02e055(regime);
                    bencher.iter(|| rust_d59b69b9fc02e055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D59B69B9FC02E055.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d59b69b9fc02e055(regime);
                    bencher.iter(|| reference_d59b69b9fc02e055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C746C6F775EA178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c746c6f775ea178(regime);
                    bencher.iter(|| rust_3c746c6f775ea178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C746C6F775EA178.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c746c6f775ea178(regime);
                    bencher.iter(|| reference_3c746c6f775ea178(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2F32DAAE370A57CE , REFERENCE_2F32DAAE370A57CE , RUST_6F9C8E29740FD14D , REFERENCE_6F9C8E29740FD14D , RUST_5FBA82E65F182714 , REFERENCE_5FBA82E65F182714 , RUST_98153ED14F845200 , REFERENCE_98153ED14F845200 , RUST_72C7283BD696859E , REFERENCE_72C7283BD696859E , RUST_6FD3F4F894261A7F , REFERENCE_6FD3F4F894261A7F , RUST_FDCDD9EAB37FF8F5 , REFERENCE_FDCDD9EAB37FF8F5 , RUST_94494F85CA2D9258 , REFERENCE_94494F85CA2D9258 , RUST_CCFE9488B3DD42ED , REFERENCE_CCFE9488B3DD42ED , RUST_055B73EC81764798 , REFERENCE_055B73EC81764798 , RUST_B69D710D9F522869 , REFERENCE_B69D710D9F522869 , RUST_7FBB55E85568E213 , REFERENCE_7FBB55E85568E213 , RUST_7FBB8DE85569413B , REFERENCE_7FBB8DE85569413B , RUST_03AC98E37796B6DE , REFERENCE_03AC98E37796B6DE , RUST_C6557A0522E84E4F , REFERENCE_C6557A0522E84E4F , RUST_F42265B3DEFE1E7F , REFERENCE_F42265B3DEFE1E7F , RUST_D9F78FF7C09E6F61 , REFERENCE_D9F78FF7C09E6F61 , RUST_56971F12730A729E , REFERENCE_56971F12730A729E , RUST_F7B7E45A205B6E2C , REFERENCE_F7B7E45A205B6E2C , RUST_1D9E24182CEE98C2 , REFERENCE_1D9E24182CEE98C2 , RUST_7CE7D3E5076D8DE2 , REFERENCE_7CE7D3E5076D8DE2 , RUST_A1C4080EA9B61AEA , REFERENCE_A1C4080EA9B61AEA , RUST_DE78241F96C74526 , REFERENCE_DE78241F96C74526 , RUST_02CDBD11E5DACC9C , REFERENCE_02CDBD11E5DACC9C , RUST_26E8B2CC2681F112 , REFERENCE_26E8B2CC2681F112 , RUST_734763A45E1FD1E1 , REFERENCE_734763A45E1FD1E1 , RUST_075A8DB586ECA0F3 , REFERENCE_075A8DB586ECA0F3 , RUST_01869A046AFF961E , REFERENCE_01869A046AFF961E , RUST_BFF03924AE7B6310 , REFERENCE_BFF03924AE7B6310 , RUST_B3F4159F60B21154 , REFERENCE_B3F4159F60B21154 , RUST_D59B69B9FC02E055 , REFERENCE_D59B69B9FC02E055 , RUST_3C746C6F775EA178 , REFERENCE_3C746C6F775EA178] , } , } ,);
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
