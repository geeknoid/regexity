//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_ascii_anchored_000";
regexity::regex!(Native0, "^([a-zA-Z]):/", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([a-zA-Z]):/", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[0-9-]", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[0-9-]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[./\\\\]", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[./\\\\]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z0-9]$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9]$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-zA-Z]:/", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-zA-Z]:/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z]\\:\\\\", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-zA-Z]\\:\\\\", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[A-z]:", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[A-z]:", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-zA-Z]\\:\\\\$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-zA-Z]\\:\\\\$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z]\\:$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z]\\:$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^/([a-zA-Z]:/)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^/([a-zA-Z]:/)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^on[A-Z]", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^on[A-Z]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^Q[A-Z]$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^Q[A-Z]$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?i)^<\\?xml", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?i)^<\\?xml", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?i)^!DOCTYPE", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?i)^!DOCTYPE", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\u{1b}\\[\\?2004;[0-4]\\$y", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\u{1b}\\[\\?2004;[0-4]\\$y", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Underfull \\\\[hv]box", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Underfull \\\\[hv]box", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^Overfull \\\\[hv]box", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^Overfull \\\\[hv]box", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?m)^[I{]", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?m)^[I{]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?i)\\b((HC))\\b", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?i)\\b((HC))\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?i)\\b((PROPER))\\b", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?i)\\b((PROPER))\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?i)\\b((UNRATED))\\b", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?i)\\b((UNRATED))\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?i)\\b((3D))\\b", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?i)\\b((3D))\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(?i)\\b(R([0-9]))\\b", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(?i)\\b(R([0-9]))\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[a-zA-Z0-9]$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[a-zA-Z0-9]$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
static ENTRIES: [support::Entry; 24usize] = [
    support::Entry {
        local: 0usize,
        index: 16091usize,
        id: "41332dde97d7be7d",
        pattern: "^([a-zA-Z]):/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/docker/mcp-gateway/blob/a21c0ac1c1e7a9f01a4b713a40d9a3b4c32d722b/pkg/eval/paths.go#L10",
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
        index: 16089usize,
        id: "8f0d4e75bfb11842",
        pattern: "^[0-9-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/network/validate/virtual_network_rule_name.go#L17",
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
        index: 11010usize,
        id: "c0100b26ec318600",
        pattern: "^[./\\\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/bisync/bilib/files.go",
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
        index: 16450usize,
        id: "5981c7dc900b1a4d",
        pattern: "^[a-zA-Z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/mysql/db-simulation/app/syntax/builtin_rule.go#L38",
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
        index: 11554usize,
        id: "31ccb765681b98b2",
        pattern: "^[a-zA-Z]:/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/pkg/chart/loader/archive/archive.go",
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
        index: 11580usize,
        id: "449496e0f4d38d4f",
        pattern: "^[a-zA-Z]\\:\\\\",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/lib/file/unc_windows.go",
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
        index: 11216usize,
        id: "e7bcd369c0b97e79",
        pattern: "^[A-z]:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/confmap/resolver.go",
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
        index: 11581usize,
        id: "5c09cb4003794cd1",
        pattern: "^[a-zA-Z]\\:\\\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/cmount/mountpoint_windows.go",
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
        index: 11579usize,
        id: "e1151b508dce0871",
        pattern: "^[a-zA-Z]\\:$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/cmount/mountpoint_windows.go",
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
        index: 10430usize,
        id: "bdd84c8b14e43d54",
        pattern: "^/([a-zA-Z]:/)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/x509_cert/x509_cert.go",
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
        index: 16695usize,
        id: "7aae17164fafb2b2",
        pattern: "^on[A-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L75",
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
        index: 16238usize,
        id: "aa6a56090a1deb3e",
        pattern: "^Q[A-Z]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/adamf/jetway/blob/133df0ddb25142462832331f70cf9020e40ec59d/pkg/typeb/typeb.go#L253",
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
        index: 15699usize,
        id: "47dc44ffb7929716",
        pattern: "(?i)^<\\?xml",
        engine: "Go regexp (RE2)",
        url: "https://github.com/harness/harness/blob/d37bf50c458f12d72d9167024962761052190698/app/api/handler/repo/raw.go#L92",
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
        index: 1503usize,
        id: "3bbf8a11aa1b680f",
        pattern: "(?i)^!DOCTYPE",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/publisher/htmlElementsCollector.go",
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
        index: 8573usize,
        id: "71595ebbc79f3405",
        pattern: "^\u{1b}\\[\\?2004;[0-4]\\$y",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/tui/light.go",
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
        index: 16641usize,
        id: "ac373deaa5c61f9b",
        pattern: "^Underfull \\\\[hv]box",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L141",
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
        index: 16640usize,
        id: "bcf3c66ff20671b1",
        pattern: "^Overfull \\\\[hv]box",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L140",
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
        index: 15994usize,
        id: "c5b046fdd2b5e298",
        pattern: "(?m)^[I{]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pclange/clone20250310/blob/133d5d612e5468fcbdbf8bbebb284d0d46c3be87/staging/src/k8s.io/client-go/transport/round_trippers_test.go#L678",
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
        index: 15916usize,
        id: "3f15eee5607b15d1",
        pattern: "(?i)\\b((HC))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L39",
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
        index: 15917usize,
        id: "dd9d9c3aa8959a86",
        pattern: "(?i)\\b((PROPER))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L40",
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
        index: 15920usize,
        id: "05bdade111ad204b",
        pattern: "(?i)\\b((UNRATED))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L43",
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
        index: 15921usize,
        id: "28a47629fe1d0c83",
        pattern: "(?i)\\b((3D))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L44",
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
        index: 15908usize,
        id: "c97b9e1e82d7a372",
        pattern: "(?i)\\b(R([0-9]))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L29",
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
        index: 6160usize,
        id: "8cceb0af7e4ad289",
        pattern: "[a-zA-Z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/argo/resource_tracking.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_41332dde97d7be7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41332DDE97D7BE7D,
        GROUP_NAME,
        "count_rust_a_za_z_41332dde97d7be7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41332dde97d7be7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41332dde97d7be7d)]
    fn rust_41332dde97d7be7d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41332dde97d7be7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41332dde97d7be7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41332DDE97D7BE7D,
        GROUP_NAME,
        "count_rust_a_za_z_41332dde97d7be7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41332dde97d7be7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41332dde97d7be7d)]
    fn reference_41332dde97d7be7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41332dde97d7be7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f0d4e75bfb11842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F0D4E75BFB11842, GROUP_NAME, "count_rust_0_9_8f0d4e75bfb11842")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f0d4e75bfb11842)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f0d4e75bfb11842)]
    fn rust_8f0d4e75bfb11842(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f0d4e75bfb11842"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f0d4e75bfb11842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F0D4E75BFB11842,
        GROUP_NAME,
        "count_rust_0_9_8f0d4e75bfb11842"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f0d4e75bfb11842)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f0d4e75bfb11842)]
    fn reference_8f0d4e75bfb11842(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f0d4e75bfb11842"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0100b26ec318600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0100B26EC318600,
        GROUP_NAME,
        "count_rust_pattern_c0100b26ec318600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0100b26ec318600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0100b26ec318600)]
    fn rust_c0100b26ec318600(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0100b26ec318600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0100b26ec318600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0100B26EC318600,
        GROUP_NAME,
        "count_rust_pattern_c0100b26ec318600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0100b26ec318600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0100b26ec318600)]
    fn reference_c0100b26ec318600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0100b26ec318600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5981c7dc900b1a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5981C7DC900B1A4D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5981c7dc900b1a4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5981c7dc900b1a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5981c7dc900b1a4d)]
    fn rust_5981c7dc900b1a4d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5981c7dc900b1a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5981c7dc900b1a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5981C7DC900B1A4D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5981c7dc900b1a4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5981c7dc900b1a4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5981c7dc900b1a4d)]
    fn reference_5981c7dc900b1a4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5981c7dc900b1a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31ccb765681b98b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31CCB765681B98B2,
        GROUP_NAME,
        "count_rust_a_za_z_31ccb765681b98b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31ccb765681b98b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31ccb765681b98b2)]
    fn rust_31ccb765681b98b2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31ccb765681b98b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31ccb765681b98b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31CCB765681B98B2,
        GROUP_NAME,
        "count_rust_a_za_z_31ccb765681b98b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31ccb765681b98b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31ccb765681b98b2)]
    fn reference_31ccb765681b98b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31ccb765681b98b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_449496e0f4d38d4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_449496E0F4D38D4F,
        GROUP_NAME,
        "count_rust_a_za_z_449496e0f4d38d4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_449496e0f4d38d4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_449496e0f4d38d4f)]
    fn rust_449496e0f4d38d4f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_449496e0f4d38d4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_449496e0f4d38d4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_449496E0F4D38D4F,
        GROUP_NAME,
        "count_rust_a_za_z_449496e0f4d38d4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_449496e0f4d38d4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_449496e0f4d38d4f)]
    fn reference_449496e0f4d38d4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_449496e0f4d38d4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7bcd369c0b97e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E7BCD369C0B97E79, GROUP_NAME, "count_rust_a_z_e7bcd369c0b97e79")]
    #[bench::empty(args = (0usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7bcd369c0b97e79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7bcd369c0b97e79)]
    fn rust_e7bcd369c0b97e79(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7bcd369c0b97e79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7bcd369c0b97e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7BCD369C0B97E79,
        GROUP_NAME,
        "count_rust_a_z_e7bcd369c0b97e79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7bcd369c0b97e79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7bcd369c0b97e79)]
    fn reference_e7bcd369c0b97e79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7bcd369c0b97e79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c09cb4003794cd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C09CB4003794CD1,
        GROUP_NAME,
        "count_rust_a_za_z_5c09cb4003794cd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c09cb4003794cd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c09cb4003794cd1)]
    fn rust_5c09cb4003794cd1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c09cb4003794cd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c09cb4003794cd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C09CB4003794CD1,
        GROUP_NAME,
        "count_rust_a_za_z_5c09cb4003794cd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c09cb4003794cd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c09cb4003794cd1)]
    fn reference_5c09cb4003794cd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c09cb4003794cd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1151b508dce0871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1151B508DCE0871,
        GROUP_NAME,
        "count_rust_a_za_z_e1151b508dce0871"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1151b508dce0871)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1151b508dce0871)]
    fn rust_e1151b508dce0871(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1151b508dce0871"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1151b508dce0871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1151B508DCE0871,
        GROUP_NAME,
        "count_rust_a_za_z_e1151b508dce0871"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1151b508dce0871)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1151b508dce0871)]
    fn reference_e1151b508dce0871(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1151b508dce0871"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdd84c8b14e43d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDD84C8B14E43D54,
        GROUP_NAME,
        "count_rust_a_za_z_bdd84c8b14e43d54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdd84c8b14e43d54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdd84c8b14e43d54)]
    fn rust_bdd84c8b14e43d54(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdd84c8b14e43d54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdd84c8b14e43d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDD84C8B14E43D54,
        GROUP_NAME,
        "count_rust_a_za_z_bdd84c8b14e43d54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdd84c8b14e43d54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdd84c8b14e43d54)]
    fn reference_bdd84c8b14e43d54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdd84c8b14e43d54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aae17164fafb2b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AAE17164FAFB2B2,
        GROUP_NAME,
        "count_rust_on_a_z_7aae17164fafb2b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aae17164fafb2b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aae17164fafb2b2)]
    fn rust_7aae17164fafb2b2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aae17164fafb2b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aae17164fafb2b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AAE17164FAFB2B2,
        GROUP_NAME,
        "count_rust_on_a_z_7aae17164fafb2b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aae17164fafb2b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aae17164fafb2b2)]
    fn reference_7aae17164fafb2b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aae17164fafb2b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa6a56090a1deb3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA6A56090A1DEB3E, GROUP_NAME, "count_rust_q_a_z_aa6a56090a1deb3e")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa6a56090a1deb3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa6a56090a1deb3e)]
    fn rust_aa6a56090a1deb3e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa6a56090a1deb3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa6a56090a1deb3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA6A56090A1DEB3E,
        GROUP_NAME,
        "count_rust_q_a_z_aa6a56090a1deb3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa6a56090a1deb3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa6a56090a1deb3e)]
    fn reference_aa6a56090a1deb3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa6a56090a1deb3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47dc44ffb7929716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47DC44FFB7929716, GROUP_NAME, "count_rust_i_xml_47dc44ffb7929716")]
    #[bench::empty(args = (0usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47dc44ffb7929716)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47dc44ffb7929716)]
    fn rust_47dc44ffb7929716(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47dc44ffb7929716"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47dc44ffb7929716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47DC44FFB7929716,
        GROUP_NAME,
        "count_rust_i_xml_47dc44ffb7929716"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47dc44ffb7929716)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47dc44ffb7929716)]
    fn reference_47dc44ffb7929716(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47dc44ffb7929716"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bbf8a11aa1b680f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BBF8A11AA1B680F,
        GROUP_NAME,
        "count_rust_i_doctype_3bbf8a11aa1b680f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bbf8a11aa1b680f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bbf8a11aa1b680f)]
    fn rust_3bbf8a11aa1b680f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bbf8a11aa1b680f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bbf8a11aa1b680f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BBF8A11AA1B680F,
        GROUP_NAME,
        "count_rust_i_doctype_3bbf8a11aa1b680f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bbf8a11aa1b680f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bbf8a11aa1b680f)]
    fn reference_3bbf8a11aa1b680f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bbf8a11aa1b680f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71595ebbc79f3405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71595EBBC79F3405,
        GROUP_NAME,
        "count_rust_2004_0_4_y_71595ebbc79f3405"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71595ebbc79f3405)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71595ebbc79f3405)]
    fn rust_71595ebbc79f3405(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71595ebbc79f3405"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71595ebbc79f3405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71595EBBC79F3405,
        GROUP_NAME,
        "count_rust_2004_0_4_y_71595ebbc79f3405"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71595ebbc79f3405)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71595ebbc79f3405)]
    fn reference_71595ebbc79f3405(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71595ebbc79f3405"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac373deaa5c61f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC373DEAA5C61F9B,
        GROUP_NAME,
        "count_rust_underfull_hv_box_ac373deaa5c61f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac373deaa5c61f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac373deaa5c61f9b)]
    fn rust_ac373deaa5c61f9b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac373deaa5c61f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac373deaa5c61f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC373DEAA5C61F9B,
        GROUP_NAME,
        "count_rust_underfull_hv_box_ac373deaa5c61f9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac373deaa5c61f9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac373deaa5c61f9b)]
    fn reference_ac373deaa5c61f9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac373deaa5c61f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcf3c66ff20671b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCF3C66FF20671B1,
        GROUP_NAME,
        "count_rust_overfull_hv_box_bcf3c66ff20671b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcf3c66ff20671b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcf3c66ff20671b1)]
    fn rust_bcf3c66ff20671b1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcf3c66ff20671b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcf3c66ff20671b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCF3C66FF20671B1,
        GROUP_NAME,
        "count_rust_overfull_hv_box_bcf3c66ff20671b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcf3c66ff20671b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcf3c66ff20671b1)]
    fn reference_bcf3c66ff20671b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcf3c66ff20671b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5b046fdd2b5e298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C5B046FDD2B5E298, GROUP_NAME, "count_rust_m_i_c5b046fdd2b5e298")]
    #[bench::empty(args = (0usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5b046fdd2b5e298)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5b046fdd2b5e298)]
    fn rust_c5b046fdd2b5e298(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5b046fdd2b5e298"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5b046fdd2b5e298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5B046FDD2B5E298,
        GROUP_NAME,
        "count_rust_m_i_c5b046fdd2b5e298"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5b046fdd2b5e298)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5b046fdd2b5e298)]
    fn reference_c5b046fdd2b5e298(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5b046fdd2b5e298"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f15eee5607b15d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F15EEE5607B15D1,
        GROUP_NAME,
        "count_rust_i_b_hc_b_3f15eee5607b15d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f15eee5607b15d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f15eee5607b15d1)]
    fn rust_3f15eee5607b15d1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f15eee5607b15d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f15eee5607b15d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F15EEE5607B15D1,
        GROUP_NAME,
        "count_rust_i_b_hc_b_3f15eee5607b15d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f15eee5607b15d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f15eee5607b15d1)]
    fn reference_3f15eee5607b15d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f15eee5607b15d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9d9c3aa8959a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9D9C3AA8959A86,
        GROUP_NAME,
        "count_rust_i_b_proper_b_dd9d9c3aa8959a86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9d9c3aa8959a86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9d9c3aa8959a86)]
    fn rust_dd9d9c3aa8959a86(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9d9c3aa8959a86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9d9c3aa8959a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9D9C3AA8959A86,
        GROUP_NAME,
        "count_rust_i_b_proper_b_dd9d9c3aa8959a86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9d9c3aa8959a86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9d9c3aa8959a86)]
    fn reference_dd9d9c3aa8959a86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9d9c3aa8959a86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05bdade111ad204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05BDADE111AD204B,
        GROUP_NAME,
        "count_rust_i_b_unrated_b_05bdade111ad204b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05bdade111ad204b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05bdade111ad204b)]
    fn rust_05bdade111ad204b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05bdade111ad204b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05bdade111ad204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05BDADE111AD204B,
        GROUP_NAME,
        "count_rust_i_b_unrated_b_05bdade111ad204b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05bdade111ad204b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05bdade111ad204b)]
    fn reference_05bdade111ad204b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05bdade111ad204b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28a47629fe1d0c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28A47629FE1D0C83,
        GROUP_NAME,
        "count_rust_i_b_3d_b_28a47629fe1d0c83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28a47629fe1d0c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28a47629fe1d0c83)]
    fn rust_28a47629fe1d0c83(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28a47629fe1d0c83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28a47629fe1d0c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28A47629FE1D0C83,
        GROUP_NAME,
        "count_rust_i_b_3d_b_28a47629fe1d0c83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28a47629fe1d0c83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28a47629fe1d0c83)]
    fn reference_28a47629fe1d0c83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28a47629fe1d0c83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c97b9e1e82d7a372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C97B9E1E82D7A372,
        GROUP_NAME,
        "count_rust_i_b_r_0_c97b9e1e82d7a372"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c97b9e1e82d7a372)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c97b9e1e82d7a372)]
    fn rust_c97b9e1e82d7a372(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c97b9e1e82d7a372"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c97b9e1e82d7a372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C97B9E1E82D7A372,
        GROUP_NAME,
        "count_rust_i_b_r_0_c97b9e1e82d7a372"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c97b9e1e82d7a372)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c97b9e1e82d7a372)]
    fn reference_c97b9e1e82d7a372(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c97b9e1e82d7a372"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cceb0af7e4ad289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CCEB0AF7E4AD289,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8cceb0af7e4ad289"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cceb0af7e4ad289)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cceb0af7e4ad289)]
    fn rust_8cceb0af7e4ad289(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cceb0af7e4ad289"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cceb0af7e4ad289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CCEB0AF7E4AD289,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8cceb0af7e4ad289"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cceb0af7e4ad289)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cceb0af7e4ad289)]
    fn reference_8cceb0af7e4ad289(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cceb0af7e4ad289"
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
                criterion::BenchmarkId::new(RUST_41332DDE97D7BE7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41332dde97d7be7d(regime);
                    bencher.iter(|| rust_41332dde97d7be7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41332DDE97D7BE7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41332dde97d7be7d(regime);
                    bencher.iter(|| reference_41332dde97d7be7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F0D4E75BFB11842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f0d4e75bfb11842(regime);
                    bencher.iter(|| rust_8f0d4e75bfb11842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F0D4E75BFB11842.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f0d4e75bfb11842(regime);
                    bencher.iter(|| reference_8f0d4e75bfb11842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0100B26EC318600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0100b26ec318600(regime);
                    bencher.iter(|| rust_c0100b26ec318600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0100B26EC318600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0100b26ec318600(regime);
                    bencher.iter(|| reference_c0100b26ec318600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5981C7DC900B1A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5981c7dc900b1a4d(regime);
                    bencher.iter(|| rust_5981c7dc900b1a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5981C7DC900B1A4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5981c7dc900b1a4d(regime);
                    bencher.iter(|| reference_5981c7dc900b1a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31CCB765681B98B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31ccb765681b98b2(regime);
                    bencher.iter(|| rust_31ccb765681b98b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31CCB765681B98B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31ccb765681b98b2(regime);
                    bencher.iter(|| reference_31ccb765681b98b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_449496E0F4D38D4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_449496e0f4d38d4f(regime);
                    bencher.iter(|| rust_449496e0f4d38d4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_449496E0F4D38D4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_449496e0f4d38d4f(regime);
                    bencher.iter(|| reference_449496e0f4d38d4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7BCD369C0B97E79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7bcd369c0b97e79(regime);
                    bencher.iter(|| rust_e7bcd369c0b97e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7BCD369C0B97E79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7bcd369c0b97e79(regime);
                    bencher.iter(|| reference_e7bcd369c0b97e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C09CB4003794CD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c09cb4003794cd1(regime);
                    bencher.iter(|| rust_5c09cb4003794cd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C09CB4003794CD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c09cb4003794cd1(regime);
                    bencher.iter(|| reference_5c09cb4003794cd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1151B508DCE0871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1151b508dce0871(regime);
                    bencher.iter(|| rust_e1151b508dce0871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1151B508DCE0871.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1151b508dce0871(regime);
                    bencher.iter(|| reference_e1151b508dce0871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDD84C8B14E43D54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdd84c8b14e43d54(regime);
                    bencher.iter(|| rust_bdd84c8b14e43d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDD84C8B14E43D54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdd84c8b14e43d54(regime);
                    bencher.iter(|| reference_bdd84c8b14e43d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AAE17164FAFB2B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aae17164fafb2b2(regime);
                    bencher.iter(|| rust_7aae17164fafb2b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AAE17164FAFB2B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aae17164fafb2b2(regime);
                    bencher.iter(|| reference_7aae17164fafb2b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA6A56090A1DEB3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa6a56090a1deb3e(regime);
                    bencher.iter(|| rust_aa6a56090a1deb3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA6A56090A1DEB3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa6a56090a1deb3e(regime);
                    bencher.iter(|| reference_aa6a56090a1deb3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47DC44FFB7929716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47dc44ffb7929716(regime);
                    bencher.iter(|| rust_47dc44ffb7929716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47DC44FFB7929716.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47dc44ffb7929716(regime);
                    bencher.iter(|| reference_47dc44ffb7929716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BBF8A11AA1B680F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bbf8a11aa1b680f(regime);
                    bencher.iter(|| rust_3bbf8a11aa1b680f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BBF8A11AA1B680F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bbf8a11aa1b680f(regime);
                    bencher.iter(|| reference_3bbf8a11aa1b680f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71595EBBC79F3405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71595ebbc79f3405(regime);
                    bencher.iter(|| rust_71595ebbc79f3405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71595EBBC79F3405.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71595ebbc79f3405(regime);
                    bencher.iter(|| reference_71595ebbc79f3405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC373DEAA5C61F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac373deaa5c61f9b(regime);
                    bencher.iter(|| rust_ac373deaa5c61f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC373DEAA5C61F9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac373deaa5c61f9b(regime);
                    bencher.iter(|| reference_ac373deaa5c61f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCF3C66FF20671B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcf3c66ff20671b1(regime);
                    bencher.iter(|| rust_bcf3c66ff20671b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCF3C66FF20671B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcf3c66ff20671b1(regime);
                    bencher.iter(|| reference_bcf3c66ff20671b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5B046FDD2B5E298.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5b046fdd2b5e298(regime);
                    bencher.iter(|| rust_c5b046fdd2b5e298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5B046FDD2B5E298.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5b046fdd2b5e298(regime);
                    bencher.iter(|| reference_c5b046fdd2b5e298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F15EEE5607B15D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f15eee5607b15d1(regime);
                    bencher.iter(|| rust_3f15eee5607b15d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F15EEE5607B15D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f15eee5607b15d1(regime);
                    bencher.iter(|| reference_3f15eee5607b15d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9D9C3AA8959A86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9d9c3aa8959a86(regime);
                    bencher.iter(|| rust_dd9d9c3aa8959a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9D9C3AA8959A86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9d9c3aa8959a86(regime);
                    bencher.iter(|| reference_dd9d9c3aa8959a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05BDADE111AD204B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05bdade111ad204b(regime);
                    bencher.iter(|| rust_05bdade111ad204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05BDADE111AD204B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05bdade111ad204b(regime);
                    bencher.iter(|| reference_05bdade111ad204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28A47629FE1D0C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28a47629fe1d0c83(regime);
                    bencher.iter(|| rust_28a47629fe1d0c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28A47629FE1D0C83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28a47629fe1d0c83(regime);
                    bencher.iter(|| reference_28a47629fe1d0c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C97B9E1E82D7A372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c97b9e1e82d7a372(regime);
                    bencher.iter(|| rust_c97b9e1e82d7a372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C97B9E1E82D7A372.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c97b9e1e82d7a372(regime);
                    bencher.iter(|| reference_c97b9e1e82d7a372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CCEB0AF7E4AD289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cceb0af7e4ad289(regime);
                    bencher.iter(|| rust_8cceb0af7e4ad289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CCEB0AF7E4AD289.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cceb0af7e4ad289(regime);
                    bencher.iter(|| reference_8cceb0af7e4ad289(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_41332DDE97D7BE7D , REFERENCE_41332DDE97D7BE7D , RUST_8F0D4E75BFB11842 , REFERENCE_8F0D4E75BFB11842 , RUST_C0100B26EC318600 , REFERENCE_C0100B26EC318600 , RUST_5981C7DC900B1A4D , REFERENCE_5981C7DC900B1A4D , RUST_31CCB765681B98B2 , REFERENCE_31CCB765681B98B2 , RUST_449496E0F4D38D4F , REFERENCE_449496E0F4D38D4F , RUST_E7BCD369C0B97E79 , REFERENCE_E7BCD369C0B97E79 , RUST_5C09CB4003794CD1 , REFERENCE_5C09CB4003794CD1 , RUST_E1151B508DCE0871 , REFERENCE_E1151B508DCE0871 , RUST_BDD84C8B14E43D54 , REFERENCE_BDD84C8B14E43D54 , RUST_7AAE17164FAFB2B2 , REFERENCE_7AAE17164FAFB2B2 , RUST_AA6A56090A1DEB3E , REFERENCE_AA6A56090A1DEB3E , RUST_47DC44FFB7929716 , REFERENCE_47DC44FFB7929716 , RUST_3BBF8A11AA1B680F , REFERENCE_3BBF8A11AA1B680F , RUST_71595EBBC79F3405 , REFERENCE_71595EBBC79F3405 , RUST_AC373DEAA5C61F9B , REFERENCE_AC373DEAA5C61F9B , RUST_BCF3C66FF20671B1 , REFERENCE_BCF3C66FF20671B1 , RUST_C5B046FDD2B5E298 , REFERENCE_C5B046FDD2B5E298 , RUST_3F15EEE5607B15D1 , REFERENCE_3F15EEE5607B15D1 , RUST_DD9D9C3AA8959A86 , REFERENCE_DD9D9C3AA8959A86 , RUST_05BDADE111AD204B , REFERENCE_05BDADE111AD204B , RUST_28A47629FE1D0C83 , REFERENCE_28A47629FE1D0C83 , RUST_C97B9E1E82D7A372 , REFERENCE_C97B9E1E82D7A372 , RUST_8CCEB0AF7E4AD289 , REFERENCE_8CCEB0AF7E4AD289] , } , } ,);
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
