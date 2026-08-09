//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_002";
regexity::regex!(Native0, "^[A-Za-z0-9./_:-]+$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[A-Za-z0-9./_:-]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[A-Za-z0-9_\\- ]+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[A-Za-z0-9_\\- ]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[0-9]{6,}$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[0-9]{6,}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z0-9_@.-]+$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9_@.-]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-zA-Z0-9_.-]+$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-zA-Z0-9_.-]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[A-Za-z0-9._+-]+$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[A-Za-z0-9._+-]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-zA-Z0-9]+$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z0-9]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-zA-Z0-9 /_.-]+$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-zA-Z0-9 /_.-]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z0-9_ .]+$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z0-9_ .]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[0-9a-f]+$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[0-9a-f]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z0-9_.-]+$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z0-9_.-]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-z0-9-]+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-z0-9-]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9]{12,}$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9]{12,}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[A-Za-z0-9._\\-*?]+$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[A-Za-z0-9._\\-*?]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-zA-Z0-9 _-]+$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-zA-Z0-9 _-]+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[A-Za-z0-9_.+-]+$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[A-Za-z0-9_.+-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-z0-9/-]+$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-z0-9/-]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[A-Za-z0-9._-]+$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[A-Za-z0-9._-]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-zA-Z0-9-=]+$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-zA-Z0-9-=]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[A-Za-z0-9.=():, ]+$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[A-Za-z0-9.=():, ]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[-a-z0-9]+$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[-a-z0-9]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[0-9,-.]+$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[0-9,-.]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-zA-Z0-9-_]+$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-zA-Z0-9-_]+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[[:word:]\\.\\-\\:]+$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[[:word:]\\.\\-\\:]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[a-z0-9_.-]+$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[a-z0-9_.-]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[\\. ]+$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[\\. ]+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\A[a-zA-Z0-9@._+-]+\\z", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\A[a-zA-Z0-9@._+-]+\\z", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[0-9a-zA-Z-.]+$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[0-9a-zA-Z-.]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[a-zA-Z0-9\\-\\+_]+$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[a-zA-Z0-9\\-\\+_]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[A-Za-z0-9\\-_]+$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[A-Za-z0-9\\-_]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[a-zA-Z0-9_-]+$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[a-zA-Z0-9_-]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[!#$%&'*+.^_`|~0-9A-Za-z-]+$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[!#$%&'*+.^_`|~0-9A-Za-z-]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11175usize,
        id: "075d34edecb52987",
        pattern: "^[A-Za-z0-9./_:-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fstest/runs/run.go",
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
        index: 16497usize,
        id: "116847114312b7ea",
        pattern: "^[A-Za-z0-9_\\- ]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tagumasa/vorpalstacks/blob/0cd52f38e8269f9a9c84da0ac2dc06b782f89dce/internal/services/aws/appsync/validators.go#L308",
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
        index: 11074usize,
        id: "154d3b9239ca41c3",
        pattern: "^[0-9]{6,}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/scwallet/wallet.go",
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
        index: 16119usize,
        id: "18c980846f7da916",
        pattern: "^[a-zA-Z0-9_@.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wso2/agent-manager/blob/d7fe0c1828c5baef564cc4f3d250940f16ba2632/agent-manager-service/utils/validation.go#L29",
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
        index: 11533usize,
        id: "1b089eee60386b30",
        pattern: "^[a-zA-Z0-9_.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/build.go",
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
        index: 15933usize,
        id: "1f8a3458f70c2249",
        pattern: "^[A-Za-z0-9._+-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rpickz/jarvix/blob/aaff72a9bcb477235ce58828ee09393d9c4e6d90/internal/routine/launch.go#L395",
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
        index: 11520usize,
        id: "226e12c8c2b29e9c",
        pattern: "^[a-zA-Z0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/fichier/api.go",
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
        index: 15753usize,
        id: "2918724e2a35cf0d",
        pattern: "^[a-zA-Z0-9 /_.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/apps/provisioning/pkg/safepath/safe.go#L28",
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
        index: 15743usize,
        id: "32a165593c7d1881",
        pattern: "^[a-zA-Z0-9_ .]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/compile/internal/ir/html.go#L790",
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
        index: 16362usize,
        id: "3533199b55563450",
        pattern: "^[0-9a-f]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dayvidpham/bestiary/blob/4d66596a14bb9d2a35ff72fc68c07663103764f8/version_test.go#L149",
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
        index: 16183usize,
        id: "391bb1670275fcf0",
        pattern: "^[A-Za-z0-9_.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TykTechnologies/tyk/blob/929f8f6c7b673c7ab20844f510a1b512f9a2fd7b/apidef/oas/mcp_proxy_derive.go#L618",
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
        index: 11442usize,
        id: "3a9918b4c1310f4d",
        pattern: "^[a-z0-9-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/.github/actions/build-docker-images/scripts/main.go",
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
        index: 11067usize,
        id: "47ee57b6daa2518c",
        pattern: "^[0-9]{12,}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/scwallet/wallet.go",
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
        index: 11178usize,
        id: "58dc9a697c9b7e45",
        pattern: "^[A-Za-z0-9._\\-*?]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/plugin_selector.go",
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
        index: 16120usize,
        id: "5e879421d367ae54",
        pattern: "^[a-zA-Z0-9 _-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wso2/agent-manager/blob/d7fe0c1828c5baef564cc4f3d250940f16ba2632/agent-manager-service/utils/validation.go#L69",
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
        index: 15936usize,
        id: "64cc20ab58f0cd8f",
        pattern: "^[A-Za-z0-9_.+-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/HealthLedgerNetwork/Hyperledger-Fabric/blob/a928a7296dc37ba38b3b48528595bd8684ab5d4f/core/scc/lscc/lscc.go#L55",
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
        index: 16611usize,
        id: "697e548fafefa95c",
        pattern: "^[a-z0-9/-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/google/osv-scalibr/blob/87a1418f14c561f33139c98fbd562f3b72831a6f/enricher/enricherlist/list_test.go#L29",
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
        index: 11176usize,
        id: "6be0efa1b67bb9aa",
        pattern: "^[A-Za-z0-9._-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/plugin_selector.go",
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
        index: 11489usize,
        id: "6dd3ec8eaf442962",
        pattern: "^[a-zA-Z0-9-=]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/diff/diff.go",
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
        index: 16190usize,
        id: "7089f11f0aa6c500",
        pattern: "^[A-Za-z0-9.=():, ]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/retina/blob/9ed63b100d6a25ae84c4122c7e6f57f56652cdf4/pkg/capture/provider/network_capture_win.go#L32",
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
        index: 11005usize,
        id: "7df31ee2a72508dd",
        pattern: "^[-a-z0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/util/validation/validation.go",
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
        index: 11020usize,
        id: "8865c3a357c62855",
        pattern: "^[0-9,-.]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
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
        index: 11498usize,
        id: "9de0f58a2bab52a4",
        pattern: "^[a-zA-Z0-9-_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internalshared/configutil/kms.go",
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
        index: 11227usize,
        id: "a00438ba1bcac50b",
        pattern: "^[[:word:]\\.\\-\\:]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/muxer/tcp/matcher_v2.go",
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
        index: 11474usize,
        id: "a24bd00c42426f80",
        pattern: "^[a-z0-9_.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
        index: 11237usize,
        id: "ab9fc77102e554a8",
        pattern: "^[\\. ]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 7143usize,
        id: "b097a4e897a0fee0",
        pattern: "\\A[a-zA-Z0-9@._+-]+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/arch/metadata.go",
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
        index: 11111usize,
        id: "bc2c3f581a093689",
        pattern: "^[0-9a-zA-Z-.]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/storage/remote/azuread/azuread.go",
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
        index: 16680usize,
        id: "bcaa80ac6b28cfdd",
        pattern: "^[a-zA-Z0-9\\-\\+_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/GregBaron/mattermost-mysandbox/blob/8f7d2b35c8844267c3d0c9ca6279c3bc6dbf0a30/server/channels/web/context.go#L594",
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
        index: 16137usize,
        id: "c8cb6cd459b6b180",
        pattern: "^[A-Za-z0-9\\-_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SolaceProducts/terraform-provider-solacebroker/blob/84416f027e1f731cf0c24ed540ed206d5c073fbc/internal/broker/generated/MsgVpnTelemetryProfileTraceFilterSubscription.go#L98",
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
        index: 11530usize,
        id: "cba7903e21a02b7c",
        pattern: "^[a-zA-Z0-9_-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/chart/v3/chart.go",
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
        index: 16332usize,
        id: "d279be028dc9836f",
        pattern: "^[!#$%&'*+.^_`|~0-9A-Za-z-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/polymetrics-ai/cli/blob/813f457a925f7ee3fe3bea101a43e445992c8552/internal/connectors/engine/bundle.go#L30",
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
    fn setup_rust_075d34edecb52987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_075D34EDECB52987,
        GROUP_NAME,
        "count_rust_a_za_z0_9_075d34edecb52987"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_075d34edecb52987)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_075d34edecb52987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_075d34edecb52987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_075d34edecb52987)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_075d34edecb52987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_075d34edecb52987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_075d34edecb52987)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_075d34edecb52987)]
    #[bench::space_run(args = (8usize), setup = setup_rust_075d34edecb52987)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_075d34edecb52987)]
    #[bench::alternating(args = (10usize), setup = setup_rust_075d34edecb52987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_075d34edecb52987)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_075d34edecb52987)]
    fn rust_075d34edecb52987(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_075d34edecb52987"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075d34edecb52987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075D34EDECB52987,
        GROUP_NAME,
        "count_rust_a_za_z0_9_075d34edecb52987"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075d34edecb52987)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075d34edecb52987)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075d34edecb52987)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075d34edecb52987)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075d34edecb52987)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075d34edecb52987)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075d34edecb52987)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075d34edecb52987)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075d34edecb52987)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075d34edecb52987)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075d34edecb52987)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075d34edecb52987)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075d34edecb52987)]
    fn reference_075d34edecb52987(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075d34edecb52987"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_116847114312b7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_116847114312B7EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_116847114312b7ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_116847114312b7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_116847114312b7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_116847114312b7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_116847114312b7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_116847114312b7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_116847114312b7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_116847114312b7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_116847114312b7ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_116847114312b7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_116847114312b7ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_116847114312b7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_116847114312b7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_116847114312b7ea)]
    fn rust_116847114312b7ea(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_116847114312b7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_116847114312b7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_116847114312B7EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_116847114312b7ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_116847114312b7ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_116847114312b7ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_116847114312b7ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_116847114312b7ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_116847114312b7ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_116847114312b7ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_116847114312b7ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_116847114312b7ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_116847114312b7ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_116847114312b7ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_116847114312b7ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_116847114312b7ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_116847114312b7ea)]
    fn reference_116847114312b7ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_116847114312b7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_154d3b9239ca41c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_154D3B9239CA41C3, GROUP_NAME, "count_rust_0_9_6_154d3b9239ca41c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_154d3b9239ca41c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_154d3b9239ca41c3)]
    fn rust_154d3b9239ca41c3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_154d3b9239ca41c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_154d3b9239ca41c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_154D3B9239CA41C3,
        GROUP_NAME,
        "count_rust_0_9_6_154d3b9239ca41c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_154d3b9239ca41c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_154d3b9239ca41c3)]
    fn reference_154d3b9239ca41c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_154d3b9239ca41c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18c980846f7da916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18C980846F7DA916,
        GROUP_NAME,
        "count_rust_a_za_z0_9_18c980846f7da916"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18c980846f7da916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18c980846f7da916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18c980846f7da916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18c980846f7da916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18c980846f7da916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18c980846f7da916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18c980846f7da916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18c980846f7da916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18c980846f7da916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18c980846f7da916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18c980846f7da916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18c980846f7da916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18c980846f7da916)]
    fn rust_18c980846f7da916(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18c980846f7da916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c980846f7da916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C980846F7DA916,
        GROUP_NAME,
        "count_rust_a_za_z0_9_18c980846f7da916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c980846f7da916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c980846f7da916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c980846f7da916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c980846f7da916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c980846f7da916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c980846f7da916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c980846f7da916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c980846f7da916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c980846f7da916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c980846f7da916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c980846f7da916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c980846f7da916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c980846f7da916)]
    fn reference_18c980846f7da916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c980846f7da916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b089eee60386b30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B089EEE60386B30,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b089eee60386b30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b089eee60386b30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b089eee60386b30)]
    fn rust_1b089eee60386b30(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b089eee60386b30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b089eee60386b30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B089EEE60386B30,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b089eee60386b30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b089eee60386b30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b089eee60386b30)]
    fn reference_1b089eee60386b30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b089eee60386b30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f8a3458f70c2249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F8A3458F70C2249,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1f8a3458f70c2249"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f8a3458f70c2249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f8a3458f70c2249)]
    fn rust_1f8a3458f70c2249(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f8a3458f70c2249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f8a3458f70c2249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F8A3458F70C2249,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1f8a3458f70c2249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f8a3458f70c2249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f8a3458f70c2249)]
    fn reference_1f8a3458f70c2249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f8a3458f70c2249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_226e12c8c2b29e9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_226E12C8C2B29E9C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_226e12c8c2b29e9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_226e12c8c2b29e9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_226e12c8c2b29e9c)]
    fn rust_226e12c8c2b29e9c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_226e12c8c2b29e9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_226e12c8c2b29e9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_226E12C8C2B29E9C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_226e12c8c2b29e9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_226e12c8c2b29e9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_226e12c8c2b29e9c)]
    fn reference_226e12c8c2b29e9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_226e12c8c2b29e9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2918724e2a35cf0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2918724E2A35CF0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2918724e2a35cf0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2918724e2a35cf0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2918724e2a35cf0d)]
    fn rust_2918724e2a35cf0d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2918724e2a35cf0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2918724e2a35cf0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2918724E2A35CF0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2918724e2a35cf0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2918724e2a35cf0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2918724e2a35cf0d)]
    fn reference_2918724e2a35cf0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2918724e2a35cf0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32a165593c7d1881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32A165593C7D1881,
        GROUP_NAME,
        "count_rust_a_za_z0_9_32a165593c7d1881"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32a165593c7d1881)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32a165593c7d1881)]
    fn rust_32a165593c7d1881(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32a165593c7d1881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32a165593c7d1881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32A165593C7D1881,
        GROUP_NAME,
        "count_rust_a_za_z0_9_32a165593c7d1881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32a165593c7d1881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32a165593c7d1881)]
    fn reference_32a165593c7d1881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32a165593c7d1881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3533199b55563450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3533199B55563450,
        GROUP_NAME,
        "count_rust_0_9a_f_3533199b55563450"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3533199b55563450)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3533199b55563450)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3533199b55563450)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3533199b55563450)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3533199b55563450)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3533199b55563450)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3533199b55563450)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3533199b55563450)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3533199b55563450)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3533199b55563450)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3533199b55563450)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3533199b55563450)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3533199b55563450)]
    fn rust_3533199b55563450(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3533199b55563450"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3533199b55563450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3533199B55563450,
        GROUP_NAME,
        "count_rust_0_9a_f_3533199b55563450"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3533199b55563450)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3533199b55563450)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3533199b55563450)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3533199b55563450)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3533199b55563450)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3533199b55563450)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3533199b55563450)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3533199b55563450)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3533199b55563450)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3533199b55563450)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3533199b55563450)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3533199b55563450)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3533199b55563450)]
    fn reference_3533199b55563450(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3533199b55563450"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_391bb1670275fcf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_391BB1670275FCF0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_391bb1670275fcf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_391bb1670275fcf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_391bb1670275fcf0)]
    fn rust_391bb1670275fcf0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_391bb1670275fcf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_391bb1670275fcf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_391BB1670275FCF0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_391bb1670275fcf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_391bb1670275fcf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_391bb1670275fcf0)]
    fn reference_391bb1670275fcf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_391bb1670275fcf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a9918b4c1310f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A9918B4C1310F4D,
        GROUP_NAME,
        "count_rust_a_z0_9_3a9918b4c1310f4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a9918b4c1310f4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a9918b4c1310f4d)]
    fn rust_3a9918b4c1310f4d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a9918b4c1310f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9918b4c1310f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9918B4C1310F4D,
        GROUP_NAME,
        "count_rust_a_z0_9_3a9918b4c1310f4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9918b4c1310f4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9918b4c1310f4d)]
    fn reference_3a9918b4c1310f4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9918b4c1310f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47ee57b6daa2518c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47EE57B6DAA2518C,
        GROUP_NAME,
        "count_rust_0_9_12_47ee57b6daa2518c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47ee57b6daa2518c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47ee57b6daa2518c)]
    fn rust_47ee57b6daa2518c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47ee57b6daa2518c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47ee57b6daa2518c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47EE57B6DAA2518C,
        GROUP_NAME,
        "count_rust_0_9_12_47ee57b6daa2518c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47ee57b6daa2518c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47ee57b6daa2518c)]
    fn reference_47ee57b6daa2518c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47ee57b6daa2518c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58dc9a697c9b7e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58DC9A697C9B7E45,
        GROUP_NAME,
        "count_rust_a_za_z0_9_58dc9a697c9b7e45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58dc9a697c9b7e45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58dc9a697c9b7e45)]
    fn rust_58dc9a697c9b7e45(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58dc9a697c9b7e45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58dc9a697c9b7e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58DC9A697C9B7E45,
        GROUP_NAME,
        "count_rust_a_za_z0_9_58dc9a697c9b7e45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58dc9a697c9b7e45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58dc9a697c9b7e45)]
    fn reference_58dc9a697c9b7e45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58dc9a697c9b7e45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e879421d367ae54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E879421D367AE54,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5e879421d367ae54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e879421d367ae54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e879421d367ae54)]
    fn rust_5e879421d367ae54(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e879421d367ae54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e879421d367ae54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E879421D367AE54,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5e879421d367ae54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e879421d367ae54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e879421d367ae54)]
    fn reference_5e879421d367ae54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e879421d367ae54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64cc20ab58f0cd8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64CC20AB58F0CD8F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_64cc20ab58f0cd8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64cc20ab58f0cd8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64cc20ab58f0cd8f)]
    fn rust_64cc20ab58f0cd8f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64cc20ab58f0cd8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64cc20ab58f0cd8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64CC20AB58F0CD8F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_64cc20ab58f0cd8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64cc20ab58f0cd8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64cc20ab58f0cd8f)]
    fn reference_64cc20ab58f0cd8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64cc20ab58f0cd8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_697e548fafefa95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_697E548FAFEFA95C,
        GROUP_NAME,
        "count_rust_a_z0_9_697e548fafefa95c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_697e548fafefa95c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_697e548fafefa95c)]
    fn rust_697e548fafefa95c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_697e548fafefa95c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_697e548fafefa95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_697E548FAFEFA95C,
        GROUP_NAME,
        "count_rust_a_z0_9_697e548fafefa95c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_697e548fafefa95c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_697e548fafefa95c)]
    fn reference_697e548fafefa95c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_697e548fafefa95c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6be0efa1b67bb9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BE0EFA1B67BB9AA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be0efa1b67bb9aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6be0efa1b67bb9aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6be0efa1b67bb9aa)]
    fn rust_6be0efa1b67bb9aa(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6be0efa1b67bb9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6be0efa1b67bb9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BE0EFA1B67BB9AA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be0efa1b67bb9aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6be0efa1b67bb9aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6be0efa1b67bb9aa)]
    fn reference_6be0efa1b67bb9aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6be0efa1b67bb9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dd3ec8eaf442962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DD3EC8EAF442962,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6dd3ec8eaf442962"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dd3ec8eaf442962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dd3ec8eaf442962)]
    fn rust_6dd3ec8eaf442962(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dd3ec8eaf442962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dd3ec8eaf442962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DD3EC8EAF442962,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6dd3ec8eaf442962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dd3ec8eaf442962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dd3ec8eaf442962)]
    fn reference_6dd3ec8eaf442962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dd3ec8eaf442962"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7089f11f0aa6c500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7089F11F0AA6C500,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7089f11f0aa6c500"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7089f11f0aa6c500)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7089f11f0aa6c500)]
    fn rust_7089f11f0aa6c500(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7089f11f0aa6c500"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7089f11f0aa6c500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7089F11F0AA6C500,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7089f11f0aa6c500"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7089f11f0aa6c500)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7089f11f0aa6c500)]
    fn reference_7089f11f0aa6c500(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7089f11f0aa6c500"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7df31ee2a72508dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DF31EE2A72508DD,
        GROUP_NAME,
        "count_rust_a_z0_9_7df31ee2a72508dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7df31ee2a72508dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7df31ee2a72508dd)]
    fn rust_7df31ee2a72508dd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7df31ee2a72508dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7df31ee2a72508dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DF31EE2A72508DD,
        GROUP_NAME,
        "count_rust_a_z0_9_7df31ee2a72508dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7df31ee2a72508dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7df31ee2a72508dd)]
    fn reference_7df31ee2a72508dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7df31ee2a72508dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8865c3a357c62855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8865C3A357C62855, GROUP_NAME, "count_rust_0_9_8865c3a357c62855")]
    #[bench::empty(args = (0usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8865c3a357c62855)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8865c3a357c62855)]
    fn rust_8865c3a357c62855(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8865c3a357c62855"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8865c3a357c62855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8865C3A357C62855,
        GROUP_NAME,
        "count_rust_0_9_8865c3a357c62855"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8865c3a357c62855)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8865c3a357c62855)]
    fn reference_8865c3a357c62855(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8865c3a357c62855"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9de0f58a2bab52a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DE0F58A2BAB52A4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9de0f58a2bab52a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9de0f58a2bab52a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9de0f58a2bab52a4)]
    fn rust_9de0f58a2bab52a4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9de0f58a2bab52a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9de0f58a2bab52a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DE0F58A2BAB52A4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9de0f58a2bab52a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9de0f58a2bab52a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9de0f58a2bab52a4)]
    fn reference_9de0f58a2bab52a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9de0f58a2bab52a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a00438ba1bcac50b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A00438BA1BCAC50B, GROUP_NAME, "count_rust_word_a00438ba1bcac50b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a00438ba1bcac50b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a00438ba1bcac50b)]
    fn rust_a00438ba1bcac50b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a00438ba1bcac50b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a00438ba1bcac50b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A00438BA1BCAC50B,
        GROUP_NAME,
        "count_rust_word_a00438ba1bcac50b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a00438ba1bcac50b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a00438ba1bcac50b)]
    fn reference_a00438ba1bcac50b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a00438ba1bcac50b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a24bd00c42426f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A24BD00C42426F80,
        GROUP_NAME,
        "count_rust_a_z0_9_a24bd00c42426f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a24bd00c42426f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a24bd00c42426f80)]
    fn rust_a24bd00c42426f80(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a24bd00c42426f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a24bd00c42426f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A24BD00C42426F80,
        GROUP_NAME,
        "count_rust_a_z0_9_a24bd00c42426f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a24bd00c42426f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a24bd00c42426f80)]
    fn reference_a24bd00c42426f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a24bd00c42426f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab9fc77102e554a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB9FC77102E554A8,
        GROUP_NAME,
        "count_rust_pattern_ab9fc77102e554a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab9fc77102e554a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab9fc77102e554a8)]
    fn rust_ab9fc77102e554a8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab9fc77102e554a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab9fc77102e554a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB9FC77102E554A8,
        GROUP_NAME,
        "count_rust_pattern_ab9fc77102e554a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab9fc77102e554a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab9fc77102e554a8)]
    fn reference_ab9fc77102e554a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab9fc77102e554a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b097a4e897a0fee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B097A4E897A0FEE0,
        GROUP_NAME,
        "count_rust_a_a_za_z0_b097a4e897a0fee0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b097a4e897a0fee0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b097a4e897a0fee0)]
    fn rust_b097a4e897a0fee0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b097a4e897a0fee0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b097a4e897a0fee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B097A4E897A0FEE0,
        GROUP_NAME,
        "count_rust_a_a_za_z0_b097a4e897a0fee0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b097a4e897a0fee0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b097a4e897a0fee0)]
    fn reference_b097a4e897a0fee0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b097a4e897a0fee0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc2c3f581a093689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC2C3F581A093689,
        GROUP_NAME,
        "count_rust_0_9a_za_z_bc2c3f581a093689"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc2c3f581a093689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc2c3f581a093689)]
    fn rust_bc2c3f581a093689(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc2c3f581a093689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc2c3f581a093689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC2C3F581A093689,
        GROUP_NAME,
        "count_rust_0_9a_za_z_bc2c3f581a093689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc2c3f581a093689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc2c3f581a093689)]
    fn reference_bc2c3f581a093689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc2c3f581a093689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcaa80ac6b28cfdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCAA80AC6B28CFDD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bcaa80ac6b28cfdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcaa80ac6b28cfdd)]
    fn rust_bcaa80ac6b28cfdd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcaa80ac6b28cfdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcaa80ac6b28cfdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCAA80AC6B28CFDD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bcaa80ac6b28cfdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcaa80ac6b28cfdd)]
    fn reference_bcaa80ac6b28cfdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcaa80ac6b28cfdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8cb6cd459b6b180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8CB6CD459B6B180,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8cb6cd459b6b180"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8cb6cd459b6b180)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8cb6cd459b6b180)]
    fn rust_c8cb6cd459b6b180(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8cb6cd459b6b180"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8cb6cd459b6b180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8CB6CD459B6B180,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8cb6cd459b6b180"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8cb6cd459b6b180)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8cb6cd459b6b180)]
    fn reference_c8cb6cd459b6b180(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8cb6cd459b6b180"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cba7903e21a02b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBA7903E21A02B7C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cba7903e21a02b7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cba7903e21a02b7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cba7903e21a02b7c)]
    fn rust_cba7903e21a02b7c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cba7903e21a02b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cba7903e21a02b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBA7903E21A02B7C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cba7903e21a02b7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cba7903e21a02b7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cba7903e21a02b7c)]
    fn reference_cba7903e21a02b7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cba7903e21a02b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d279be028dc9836f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D279BE028DC9836F,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d279be028dc9836f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d279be028dc9836f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d279be028dc9836f)]
    fn rust_d279be028dc9836f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d279be028dc9836f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d279be028dc9836f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D279BE028DC9836F,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d279be028dc9836f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d279be028dc9836f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d279be028dc9836f)]
    fn reference_d279be028dc9836f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d279be028dc9836f"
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
                criterion::BenchmarkId::new(RUST_075D34EDECB52987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_075d34edecb52987(regime);
                    bencher.iter(|| rust_075d34edecb52987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075D34EDECB52987.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075d34edecb52987(regime);
                    bencher.iter(|| reference_075d34edecb52987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_116847114312B7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_116847114312b7ea(regime);
                    bencher.iter(|| rust_116847114312b7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_116847114312B7EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_116847114312b7ea(regime);
                    bencher.iter(|| reference_116847114312b7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_154D3B9239CA41C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_154d3b9239ca41c3(regime);
                    bencher.iter(|| rust_154d3b9239ca41c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_154D3B9239CA41C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_154d3b9239ca41c3(regime);
                    bencher.iter(|| reference_154d3b9239ca41c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18C980846F7DA916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18c980846f7da916(regime);
                    bencher.iter(|| rust_18c980846f7da916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C980846F7DA916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c980846f7da916(regime);
                    bencher.iter(|| reference_18c980846f7da916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B089EEE60386B30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b089eee60386b30(regime);
                    bencher.iter(|| rust_1b089eee60386b30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B089EEE60386B30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b089eee60386b30(regime);
                    bencher.iter(|| reference_1b089eee60386b30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F8A3458F70C2249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f8a3458f70c2249(regime);
                    bencher.iter(|| rust_1f8a3458f70c2249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F8A3458F70C2249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f8a3458f70c2249(regime);
                    bencher.iter(|| reference_1f8a3458f70c2249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_226E12C8C2B29E9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_226e12c8c2b29e9c(regime);
                    bencher.iter(|| rust_226e12c8c2b29e9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_226E12C8C2B29E9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_226e12c8c2b29e9c(regime);
                    bencher.iter(|| reference_226e12c8c2b29e9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2918724E2A35CF0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2918724e2a35cf0d(regime);
                    bencher.iter(|| rust_2918724e2a35cf0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2918724E2A35CF0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2918724e2a35cf0d(regime);
                    bencher.iter(|| reference_2918724e2a35cf0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32A165593C7D1881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32a165593c7d1881(regime);
                    bencher.iter(|| rust_32a165593c7d1881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32A165593C7D1881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32a165593c7d1881(regime);
                    bencher.iter(|| reference_32a165593c7d1881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3533199B55563450.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3533199b55563450(regime);
                    bencher.iter(|| rust_3533199b55563450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3533199B55563450.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3533199b55563450(regime);
                    bencher.iter(|| reference_3533199b55563450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_391BB1670275FCF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_391bb1670275fcf0(regime);
                    bencher.iter(|| rust_391bb1670275fcf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_391BB1670275FCF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_391bb1670275fcf0(regime);
                    bencher.iter(|| reference_391bb1670275fcf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A9918B4C1310F4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a9918b4c1310f4d(regime);
                    bencher.iter(|| rust_3a9918b4c1310f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9918B4C1310F4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9918b4c1310f4d(regime);
                    bencher.iter(|| reference_3a9918b4c1310f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47EE57B6DAA2518C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47ee57b6daa2518c(regime);
                    bencher.iter(|| rust_47ee57b6daa2518c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47EE57B6DAA2518C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47ee57b6daa2518c(regime);
                    bencher.iter(|| reference_47ee57b6daa2518c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58DC9A697C9B7E45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58dc9a697c9b7e45(regime);
                    bencher.iter(|| rust_58dc9a697c9b7e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58DC9A697C9B7E45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58dc9a697c9b7e45(regime);
                    bencher.iter(|| reference_58dc9a697c9b7e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E879421D367AE54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e879421d367ae54(regime);
                    bencher.iter(|| rust_5e879421d367ae54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E879421D367AE54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e879421d367ae54(regime);
                    bencher.iter(|| reference_5e879421d367ae54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64CC20AB58F0CD8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64cc20ab58f0cd8f(regime);
                    bencher.iter(|| rust_64cc20ab58f0cd8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64CC20AB58F0CD8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64cc20ab58f0cd8f(regime);
                    bencher.iter(|| reference_64cc20ab58f0cd8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_697E548FAFEFA95C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_697e548fafefa95c(regime);
                    bencher.iter(|| rust_697e548fafefa95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_697E548FAFEFA95C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_697e548fafefa95c(regime);
                    bencher.iter(|| reference_697e548fafefa95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BE0EFA1B67BB9AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6be0efa1b67bb9aa(regime);
                    bencher.iter(|| rust_6be0efa1b67bb9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BE0EFA1B67BB9AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6be0efa1b67bb9aa(regime);
                    bencher.iter(|| reference_6be0efa1b67bb9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DD3EC8EAF442962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dd3ec8eaf442962(regime);
                    bencher.iter(|| rust_6dd3ec8eaf442962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DD3EC8EAF442962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dd3ec8eaf442962(regime);
                    bencher.iter(|| reference_6dd3ec8eaf442962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7089F11F0AA6C500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7089f11f0aa6c500(regime);
                    bencher.iter(|| rust_7089f11f0aa6c500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7089F11F0AA6C500.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7089f11f0aa6c500(regime);
                    bencher.iter(|| reference_7089f11f0aa6c500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DF31EE2A72508DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7df31ee2a72508dd(regime);
                    bencher.iter(|| rust_7df31ee2a72508dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DF31EE2A72508DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7df31ee2a72508dd(regime);
                    bencher.iter(|| reference_7df31ee2a72508dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8865C3A357C62855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8865c3a357c62855(regime);
                    bencher.iter(|| rust_8865c3a357c62855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8865C3A357C62855.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8865c3a357c62855(regime);
                    bencher.iter(|| reference_8865c3a357c62855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DE0F58A2BAB52A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9de0f58a2bab52a4(regime);
                    bencher.iter(|| rust_9de0f58a2bab52a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DE0F58A2BAB52A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9de0f58a2bab52a4(regime);
                    bencher.iter(|| reference_9de0f58a2bab52a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A00438BA1BCAC50B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a00438ba1bcac50b(regime);
                    bencher.iter(|| rust_a00438ba1bcac50b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A00438BA1BCAC50B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a00438ba1bcac50b(regime);
                    bencher.iter(|| reference_a00438ba1bcac50b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A24BD00C42426F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a24bd00c42426f80(regime);
                    bencher.iter(|| rust_a24bd00c42426f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A24BD00C42426F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a24bd00c42426f80(regime);
                    bencher.iter(|| reference_a24bd00c42426f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB9FC77102E554A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab9fc77102e554a8(regime);
                    bencher.iter(|| rust_ab9fc77102e554a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB9FC77102E554A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab9fc77102e554a8(regime);
                    bencher.iter(|| reference_ab9fc77102e554a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B097A4E897A0FEE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b097a4e897a0fee0(regime);
                    bencher.iter(|| rust_b097a4e897a0fee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B097A4E897A0FEE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b097a4e897a0fee0(regime);
                    bencher.iter(|| reference_b097a4e897a0fee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC2C3F581A093689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc2c3f581a093689(regime);
                    bencher.iter(|| rust_bc2c3f581a093689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC2C3F581A093689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc2c3f581a093689(regime);
                    bencher.iter(|| reference_bc2c3f581a093689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCAA80AC6B28CFDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcaa80ac6b28cfdd(regime);
                    bencher.iter(|| rust_bcaa80ac6b28cfdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCAA80AC6B28CFDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcaa80ac6b28cfdd(regime);
                    bencher.iter(|| reference_bcaa80ac6b28cfdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8CB6CD459B6B180.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8cb6cd459b6b180(regime);
                    bencher.iter(|| rust_c8cb6cd459b6b180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8CB6CD459B6B180.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8cb6cd459b6b180(regime);
                    bencher.iter(|| reference_c8cb6cd459b6b180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBA7903E21A02B7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cba7903e21a02b7c(regime);
                    bencher.iter(|| rust_cba7903e21a02b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBA7903E21A02B7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cba7903e21a02b7c(regime);
                    bencher.iter(|| reference_cba7903e21a02b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D279BE028DC9836F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d279be028dc9836f(regime);
                    bencher.iter(|| rust_d279be028dc9836f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D279BE028DC9836F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d279be028dc9836f(regime);
                    bencher.iter(|| reference_d279be028dc9836f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_075D34EDECB52987 , REFERENCE_075D34EDECB52987 , RUST_116847114312B7EA , REFERENCE_116847114312B7EA , RUST_154D3B9239CA41C3 , REFERENCE_154D3B9239CA41C3 , RUST_18C980846F7DA916 , REFERENCE_18C980846F7DA916 , RUST_1B089EEE60386B30 , REFERENCE_1B089EEE60386B30 , RUST_1F8A3458F70C2249 , REFERENCE_1F8A3458F70C2249 , RUST_226E12C8C2B29E9C , REFERENCE_226E12C8C2B29E9C , RUST_2918724E2A35CF0D , REFERENCE_2918724E2A35CF0D , RUST_32A165593C7D1881 , REFERENCE_32A165593C7D1881 , RUST_3533199B55563450 , REFERENCE_3533199B55563450 , RUST_391BB1670275FCF0 , REFERENCE_391BB1670275FCF0 , RUST_3A9918B4C1310F4D , REFERENCE_3A9918B4C1310F4D , RUST_47EE57B6DAA2518C , REFERENCE_47EE57B6DAA2518C , RUST_58DC9A697C9B7E45 , REFERENCE_58DC9A697C9B7E45 , RUST_5E879421D367AE54 , REFERENCE_5E879421D367AE54 , RUST_64CC20AB58F0CD8F , REFERENCE_64CC20AB58F0CD8F , RUST_697E548FAFEFA95C , REFERENCE_697E548FAFEFA95C , RUST_6BE0EFA1B67BB9AA , REFERENCE_6BE0EFA1B67BB9AA , RUST_6DD3EC8EAF442962 , REFERENCE_6DD3EC8EAF442962 , RUST_7089F11F0AA6C500 , REFERENCE_7089F11F0AA6C500 , RUST_7DF31EE2A72508DD , REFERENCE_7DF31EE2A72508DD , RUST_8865C3A357C62855 , REFERENCE_8865C3A357C62855 , RUST_9DE0F58A2BAB52A4 , REFERENCE_9DE0F58A2BAB52A4 , RUST_A00438BA1BCAC50B , REFERENCE_A00438BA1BCAC50B , RUST_A24BD00C42426F80 , REFERENCE_A24BD00C42426F80 , RUST_AB9FC77102E554A8 , REFERENCE_AB9FC77102E554A8 , RUST_B097A4E897A0FEE0 , REFERENCE_B097A4E897A0FEE0 , RUST_BC2C3F581A093689 , REFERENCE_BC2C3F581A093689 , RUST_BCAA80AC6B28CFDD , REFERENCE_BCAA80AC6B28CFDD , RUST_C8CB6CD459B6B180 , REFERENCE_C8CB6CD459B6B180 , RUST_CBA7903E21A02B7C , REFERENCE_CBA7903E21A02B7C , RUST_D279BE028DC9836F , REFERENCE_D279BE028DC9836F] , } , } ,);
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
