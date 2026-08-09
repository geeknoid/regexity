//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_005";
regexity::regex!(Native0, "^\\{[A-Za-z][A-Za-z0-9:._+-]*\\}`", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\{[A-Za-z][A-Za-z0-9:._+-]*\\}`", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^/eventdev/[a-z_]+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^/eventdev/[a-z_]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^TICKER-[0-9]+$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^TICKER-[0-9]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^-[a-zA-Z]+$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^-[a-zA-Z]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[.][A-Za-z0-9-_]{2,}$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[.][A-Za-z0-9-_]{2,}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^zone-[a-z0-9]+$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^zone-[a-z0-9]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^: [0-9]+:", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^: [0-9]+:", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\u{1b}\\[[0-9]+;[0-9]+R", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\u{1b}\\[[0-9]+;[0-9]+R", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^#[0-9a-fA-F]{3,6}$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^#[0-9a-fA-F]{3,6}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^#[0-9a-fA-F]{6}$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^#[0-9a-fA-F]{6}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^0x[0-9a-fA-F]{64}$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^0x[0-9a-fA-F]{64}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^r-[0-9a-z]{4,32}$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^r-[0-9a-z]{4,32}$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^sha256:[a-f0-9]{64}$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^sha256:[a-f0-9]{64}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12}$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12}$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12,24}(_segments)?$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12,24}(_segments)?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\$pbkdf2-sha[0-9]{1,3}\\$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\$pbkdf2-sha[0-9]{1,3}\\$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^main\\.[0-9a-f]{20}\\.js$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^main\\.[0-9a-f]{20}\\.js$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^pci[0-9a-f]{4}:[0-9a-f]{2}$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^pci[0-9a-f]{4}:[0-9a-f]{2}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^/[a-zA-Z0-9/_.:~-]*$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^/[a-zA-Z0-9/_.:~-]*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\x1bP[0-9;]*q", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\x1bP[0-9;]*q", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\$2[abzy]?\\$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\$2[abzy]?\\$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^dns:///?", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^dns:///?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^tailwindcss/?", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^tailwindcss/?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^/auth/token/accessors/?$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^/auth/token/accessors/?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^/sys/config/ui/headers/?$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^/sys/config/ui/headers/?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^/sys/plugins/runtimes/catalog/?$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^/sys/plugins/runtimes/catalog/?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^/sys/storage/raft/snapshot-auto/config/?$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^/sys/storage/raft/snapshot-auto/config/?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^/identity/entity/merge/?$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^/identity/entity/merge/?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^<\\/?[A-Za-z]+>?$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^<\\/?[A-Za-z]+>?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\"-?[0-9a-f]{6,}\"$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\"-?[0-9a-f]{6,}\"$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^ ERRORx? ", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^ ERRORx? ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\Ahttps?://", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\Ahttps?://", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16542usize,
        id: "1cdfc7c23153734a",
        pattern: "^\\{[A-Za-z][A-Za-z0-9:._+-]*\\}`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L57",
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
        index: 10462usize,
        id: "556ef4348ce0e726",
        pattern: "^/eventdev/[a-z_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_dlb/intel_dlb.go",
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
        index: 15969usize,
        id: "a81284016e88ef25",
        pattern: "^TICKER-[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/devices/home-assistant/internal/learn/entities/config_test.go#L44",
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
        index: 10360usize,
        id: "cb03ca88aaa4d93b",
        pattern: "^-[a-zA-Z]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/kuberc/kuberc.go",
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
        index: 16135usize,
        id: "dccbb57e50bc711d",
        pattern: "^[.][A-Za-z0-9-_]{2,}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/xmm2022/openlist-guangyapan-src/blob/69dc347e6b3ce215c50f6647c3d7e3a39c4ae6bc/drivers/crypt/driver.go#L57",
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
        index: 16052usize,
        id: "ee83b0f57baa84cb",
        pattern: "^zone-[a-z0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Foodan-Dev/danshi-backend/blob/998cbf7dd2bcd06bddeec1a36b1a00e2bb9fa884/internal/config/validate.go#L22",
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
        index: 16407usize,
        id: "bb7b485a6869f8b8",
        pattern: "^: [0-9]+:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wavetermdev/waveterm/blob/a4447c1563b2df285ab89e76c82f91e1a1a49c1e/pkg/util/shellutil/shellutil.go#L54",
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
        index: 8572usize,
        id: "b51aaac66ec08dac",
        pattern: "^\u{1b}\\[[0-9]+;[0-9]+R",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/tui/light.go",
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
        index: 8690usize,
        id: "4604cc905d14e43b",
        pattern: "^#[0-9a-fA-F]{3,6}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/tocss/sass/helpers.go",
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
        index: 8691usize,
        id: "9358da3002f76f3a",
        pattern: "^#[0-9a-fA-F]{6}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/project/column.go",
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
        index: 16580usize,
        id: "9a28112c71c2462b",
        pattern: "^0x[0-9a-fA-F]{64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aethelred-foundation/noblepay/blob/89ddffce5c16936619ee4cd16f3acf9b21788d50/services/gateway/internal/store/projection.go#L13",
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
        index: 16204usize,
        id: "afa035961b3a61c7",
        pattern: "^r-[0-9a-z]{4,32}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lacework/go-sdk/blob/32db85e6ede7c6b90b63ec2ad6589fe14978555e/lwgenerate/aws/aws.go#L374",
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
        index: 15943usize,
        id: "c543c6b513faa9a0",
        pattern: "^sha256:[a-f0-9]{64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Blizzard-cyber/TGS-RL/blob/a5b948e398deaf5f9da7f243687ed9f03a40326f/job-controller-go/compiler/compiler.go#L20",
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
        index: 12812usize,
        id: "f0c39cb8cf9dedf7",
        pattern: "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fstest/fstest.go",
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
        index: 12811usize,
        id: "2dde84f09c40617c",
        pattern: "^rclone-test-[abcdefghijklmnopqrstuvwxyz0123456789]{12,24}(_segments)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fstest/test_all/clean.go",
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
        index: 11714usize,
        id: "7e31bb372c39e353",
        pattern: "^\\$pbkdf2-sha[0-9]{1,3}\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 12712usize,
        id: "c54c4c031cea8011",
        pattern: "^main\\.[0-9a-f]{20}\\.js$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 15799usize,
        id: "df84c3a70a74d673",
        pattern: "^pci[0-9a-f]{4}:[0-9a-f]{2}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/containers/nri-plugins/blob/1adfeb7a3f5287530e6e5ee8096b35979c960283/pkg/topology/topology.go#L234",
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
        index: 10454usize,
        id: "c0c875735d59e005",
        pattern: "^/[a-zA-Z0-9/_.:~-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/config/static/static_config.go",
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
        index: 12319usize,
        id: "c8d5067527ae7a9a",
        pattern: "^\\x1bP[0-9;]*q",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 11698usize,
        id: "ca2a72f0f288fc4c",
        pattern: "^\\$2[abzy]?\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 12478usize,
        id: "332e5c1fc5891c2a",
        pattern: "^dns:///?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/exporter/otlpexporter/config.go",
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
        index: 12863usize,
        id: "f5df92b77617caa2",
        pattern: "^tailwindcss/?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/cssjs/tailwindcss.go",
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
        index: 10461usize,
        id: "20083c57beb983fd",
        pattern: "^/auth/token/accessors/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10473usize,
        id: "36651636af9defe6",
        pattern: "^/sys/config/ui/headers/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10482usize,
        id: "3db270f98d157856",
        pattern: "^/sys/plugins/runtimes/catalog/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10487usize,
        id: "a491815f364651d5",
        pattern: "^/sys/storage/raft/snapshot-auto/config/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10463usize,
        id: "aeb948737eb3c34d",
        pattern: "^/identity/entity/merge/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10581usize,
        id: "3e2ba9e943479ff9",
        pattern: "^<\\/?[A-Za-z]+>?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 16165usize,
        id: "67d73b3d6744bfc7",
        pattern: "^\"-?[0-9a-f]{6,}\"$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cloudflare/net-originframe/blob/f2961550526519bd3a22d064986ef4c2329b4e0e/webdav/prop_test.go#L692",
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
        index: 16077usize,
        id: "4b396e16e5e0b996",
        pattern: "^ ERRORx? ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DissanayakeDA/go-moive-backend-crud/blob/957107a44f6b6ee43c567d4a5ed6c380abccb812/src/go/types/check_test.go#L229",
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
        index: 15888usize,
        id: "93fbae72e1cd3a24",
        pattern: "\\Ahttps?://",
        engine: "Go regexp (RE2)",
        url: "https://github.com/git-lfs/git-lfs/blob/aece9221f8c09221a14395d964806b956289bc07/tq/adapterbase.go#L200",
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
    fn setup_rust_1cdfc7c23153734a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CDFC7C23153734A,
        GROUP_NAME,
        "count_rust_a_za_z_a_1cdfc7c23153734a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cdfc7c23153734a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cdfc7c23153734a)]
    fn rust_1cdfc7c23153734a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cdfc7c23153734a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cdfc7c23153734a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CDFC7C23153734A,
        GROUP_NAME,
        "count_rust_a_za_z_a_1cdfc7c23153734a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cdfc7c23153734a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cdfc7c23153734a)]
    fn reference_1cdfc7c23153734a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cdfc7c23153734a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_556ef4348ce0e726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_556EF4348CE0E726,
        GROUP_NAME,
        "count_rust_eventdev_a_z_556ef4348ce0e726"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::space_run(args = (8usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::alternating(args = (10usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_556ef4348ce0e726)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_556ef4348ce0e726)]
    fn rust_556ef4348ce0e726(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_556ef4348ce0e726"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_556ef4348ce0e726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_556EF4348CE0E726,
        GROUP_NAME,
        "count_rust_eventdev_a_z_556ef4348ce0e726"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_556ef4348ce0e726)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_556ef4348ce0e726)]
    fn reference_556ef4348ce0e726(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_556ef4348ce0e726"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a81284016e88ef25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A81284016E88EF25,
        GROUP_NAME,
        "count_rust_ticker_0_9_a81284016e88ef25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a81284016e88ef25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a81284016e88ef25)]
    fn rust_a81284016e88ef25(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a81284016e88ef25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a81284016e88ef25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A81284016E88EF25,
        GROUP_NAME,
        "count_rust_ticker_0_9_a81284016e88ef25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a81284016e88ef25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a81284016e88ef25)]
    fn reference_a81284016e88ef25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a81284016e88ef25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb03ca88aaa4d93b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB03CA88AAA4D93B,
        GROUP_NAME,
        "count_rust_a_za_z_cb03ca88aaa4d93b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb03ca88aaa4d93b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb03ca88aaa4d93b)]
    fn rust_cb03ca88aaa4d93b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb03ca88aaa4d93b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb03ca88aaa4d93b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB03CA88AAA4D93B,
        GROUP_NAME,
        "count_rust_a_za_z_cb03ca88aaa4d93b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb03ca88aaa4d93b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb03ca88aaa4d93b)]
    fn reference_cb03ca88aaa4d93b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb03ca88aaa4d93b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dccbb57e50bc711d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCCBB57E50BC711D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dccbb57e50bc711d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dccbb57e50bc711d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dccbb57e50bc711d)]
    fn rust_dccbb57e50bc711d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dccbb57e50bc711d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dccbb57e50bc711d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCCBB57E50BC711D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dccbb57e50bc711d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dccbb57e50bc711d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dccbb57e50bc711d)]
    fn reference_dccbb57e50bc711d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dccbb57e50bc711d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee83b0f57baa84cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE83B0F57BAA84CB,
        GROUP_NAME,
        "count_rust_zone_a_z0_9_ee83b0f57baa84cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee83b0f57baa84cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee83b0f57baa84cb)]
    fn rust_ee83b0f57baa84cb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee83b0f57baa84cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee83b0f57baa84cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE83B0F57BAA84CB,
        GROUP_NAME,
        "count_rust_zone_a_z0_9_ee83b0f57baa84cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee83b0f57baa84cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee83b0f57baa84cb)]
    fn reference_ee83b0f57baa84cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee83b0f57baa84cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb7b485a6869f8b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB7B485A6869F8B8, GROUP_NAME, "count_rust_0_9_bb7b485a6869f8b8")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb7b485a6869f8b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb7b485a6869f8b8)]
    fn rust_bb7b485a6869f8b8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb7b485a6869f8b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb7b485a6869f8b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB7B485A6869F8B8,
        GROUP_NAME,
        "count_rust_0_9_bb7b485a6869f8b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb7b485a6869f8b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb7b485a6869f8b8)]
    fn reference_bb7b485a6869f8b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb7b485a6869f8b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b51aaac66ec08dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B51AAAC66EC08DAC,
        GROUP_NAME,
        "count_rust_0_9_0_9_b51aaac66ec08dac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b51aaac66ec08dac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b51aaac66ec08dac)]
    fn rust_b51aaac66ec08dac(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b51aaac66ec08dac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b51aaac66ec08dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B51AAAC66EC08DAC,
        GROUP_NAME,
        "count_rust_0_9_0_9_b51aaac66ec08dac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b51aaac66ec08dac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b51aaac66ec08dac)]
    fn reference_b51aaac66ec08dac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b51aaac66ec08dac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4604cc905d14e43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4604CC905D14E43B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_4604cc905d14e43b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4604cc905d14e43b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4604cc905d14e43b)]
    fn rust_4604cc905d14e43b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4604cc905d14e43b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4604cc905d14e43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4604CC905D14E43B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_4604cc905d14e43b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4604cc905d14e43b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4604cc905d14e43b)]
    fn reference_4604cc905d14e43b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4604cc905d14e43b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9358da3002f76f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9358DA3002F76F3A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_9358da3002f76f3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9358da3002f76f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9358da3002f76f3a)]
    fn rust_9358da3002f76f3a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9358da3002f76f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9358da3002f76f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9358DA3002F76F3A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_9358da3002f76f3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9358da3002f76f3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9358da3002f76f3a)]
    fn reference_9358da3002f76f3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9358da3002f76f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a28112c71c2462b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A28112C71C2462B,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_9a28112c71c2462b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a28112c71c2462b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a28112c71c2462b)]
    fn rust_9a28112c71c2462b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a28112c71c2462b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a28112c71c2462b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A28112C71C2462B,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_9a28112c71c2462b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a28112c71c2462b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a28112c71c2462b)]
    fn reference_9a28112c71c2462b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a28112c71c2462b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afa035961b3a61c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFA035961B3A61C7,
        GROUP_NAME,
        "count_rust_r_0_9a_z_afa035961b3a61c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afa035961b3a61c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afa035961b3a61c7)]
    fn rust_afa035961b3a61c7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afa035961b3a61c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afa035961b3a61c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFA035961B3A61C7,
        GROUP_NAME,
        "count_rust_r_0_9a_z_afa035961b3a61c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afa035961b3a61c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afa035961b3a61c7)]
    fn reference_afa035961b3a61c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afa035961b3a61c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c543c6b513faa9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C543C6B513FAA9A0,
        GROUP_NAME,
        "count_rust_sha256_a_f0_9_c543c6b513faa9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c543c6b513faa9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c543c6b513faa9a0)]
    fn rust_c543c6b513faa9a0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c543c6b513faa9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c543c6b513faa9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C543C6B513FAA9A0,
        GROUP_NAME,
        "count_rust_sha256_a_f0_9_c543c6b513faa9a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c543c6b513faa9a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c543c6b513faa9a0)]
    fn reference_c543c6b513faa9a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c543c6b513faa9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0c39cb8cf9dedf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0C39CB8CF9DEDF7,
        GROUP_NAME,
        "count_rust_rclone_test_abcdefghijklmnop_f0c39cb8cf9dedf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0c39cb8cf9dedf7)]
    fn rust_f0c39cb8cf9dedf7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0c39cb8cf9dedf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0c39cb8cf9dedf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0C39CB8CF9DEDF7,
        GROUP_NAME,
        "count_rust_rclone_test_abcdefghijklmnop_f0c39cb8cf9dedf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0c39cb8cf9dedf7)]
    fn reference_f0c39cb8cf9dedf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0c39cb8cf9dedf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dde84f09c40617c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DDE84F09C40617C,
        GROUP_NAME,
        "count_rust_rclone_test_abcdefghijklmnop_2dde84f09c40617c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dde84f09c40617c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dde84f09c40617c)]
    fn rust_2dde84f09c40617c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dde84f09c40617c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dde84f09c40617c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DDE84F09C40617C,
        GROUP_NAME,
        "count_rust_rclone_test_abcdefghijklmnop_2dde84f09c40617c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dde84f09c40617c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dde84f09c40617c)]
    fn reference_2dde84f09c40617c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dde84f09c40617c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e31bb372c39e353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E31BB372C39E353,
        GROUP_NAME,
        "count_rust_pbkdf2_sha_0_9_7e31bb372c39e353"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e31bb372c39e353)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e31bb372c39e353)]
    fn rust_7e31bb372c39e353(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e31bb372c39e353"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e31bb372c39e353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E31BB372C39E353,
        GROUP_NAME,
        "count_rust_pbkdf2_sha_0_9_7e31bb372c39e353"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e31bb372c39e353)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e31bb372c39e353)]
    fn reference_7e31bb372c39e353(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e31bb372c39e353"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c54c4c031cea8011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C54C4C031CEA8011,
        GROUP_NAME,
        "count_rust_main_0_9a_f_c54c4c031cea8011"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c54c4c031cea8011)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c54c4c031cea8011)]
    fn rust_c54c4c031cea8011(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c54c4c031cea8011"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c54c4c031cea8011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C54C4C031CEA8011,
        GROUP_NAME,
        "count_rust_main_0_9a_f_c54c4c031cea8011"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c54c4c031cea8011)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c54c4c031cea8011)]
    fn reference_c54c4c031cea8011(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c54c4c031cea8011"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df84c3a70a74d673(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF84C3A70A74D673,
        GROUP_NAME,
        "count_rust_pci_0_9a_f_df84c3a70a74d673"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df84c3a70a74d673)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df84c3a70a74d673)]
    fn rust_df84c3a70a74d673(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df84c3a70a74d673"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df84c3a70a74d673(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF84C3A70A74D673,
        GROUP_NAME,
        "count_rust_pci_0_9a_f_df84c3a70a74d673"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df84c3a70a74d673)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df84c3a70a74d673)]
    fn reference_df84c3a70a74d673(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df84c3a70a74d673"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0c875735d59e005(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0C875735D59E005,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c0c875735d59e005"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0c875735d59e005)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0c875735d59e005)]
    fn rust_c0c875735d59e005(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0c875735d59e005"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0c875735d59e005(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0C875735D59E005,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c0c875735d59e005"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0c875735d59e005)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0c875735d59e005)]
    fn reference_c0c875735d59e005(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0c875735d59e005"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8d5067527ae7a9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8D5067527AE7A9A,
        GROUP_NAME,
        "count_rust_x1bp_0_9_q_c8d5067527ae7a9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8d5067527ae7a9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8d5067527ae7a9a)]
    fn rust_c8d5067527ae7a9a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8d5067527ae7a9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8d5067527ae7a9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8D5067527AE7A9A,
        GROUP_NAME,
        "count_rust_x1bp_0_9_q_c8d5067527ae7a9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8d5067527ae7a9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8d5067527ae7a9a)]
    fn reference_c8d5067527ae7a9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8d5067527ae7a9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca2a72f0f288fc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA2A72F0F288FC4C,
        GROUP_NAME,
        "count_rust_2_abzy_ca2a72f0f288fc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca2a72f0f288fc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca2a72f0f288fc4c)]
    fn rust_ca2a72f0f288fc4c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca2a72f0f288fc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca2a72f0f288fc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA2A72F0F288FC4C,
        GROUP_NAME,
        "count_rust_2_abzy_ca2a72f0f288fc4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca2a72f0f288fc4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca2a72f0f288fc4c)]
    fn reference_ca2a72f0f288fc4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca2a72f0f288fc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_332e5c1fc5891c2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_332E5C1FC5891C2A, GROUP_NAME, "count_rust_dns_332e5c1fc5891c2a")]
    #[bench::empty(args = (0usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_332e5c1fc5891c2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_332e5c1fc5891c2a)]
    fn rust_332e5c1fc5891c2a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_332e5c1fc5891c2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_332e5c1fc5891c2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_332E5C1FC5891C2A,
        GROUP_NAME,
        "count_rust_dns_332e5c1fc5891c2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_332e5c1fc5891c2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_332e5c1fc5891c2a)]
    fn reference_332e5c1fc5891c2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_332e5c1fc5891c2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5df92b77617caa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5DF92B77617CAA2,
        GROUP_NAME,
        "count_rust_tailwindcss_f5df92b77617caa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5df92b77617caa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5df92b77617caa2)]
    fn rust_f5df92b77617caa2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5df92b77617caa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5df92b77617caa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5DF92B77617CAA2,
        GROUP_NAME,
        "count_rust_tailwindcss_f5df92b77617caa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5df92b77617caa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5df92b77617caa2)]
    fn reference_f5df92b77617caa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5df92b77617caa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20083c57beb983fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20083C57BEB983FD,
        GROUP_NAME,
        "count_rust_auth_token_accessors_20083c57beb983fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20083c57beb983fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20083c57beb983fd)]
    fn rust_20083c57beb983fd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20083c57beb983fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20083c57beb983fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20083C57BEB983FD,
        GROUP_NAME,
        "count_rust_auth_token_accessors_20083c57beb983fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20083c57beb983fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20083c57beb983fd)]
    fn reference_20083c57beb983fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20083c57beb983fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36651636af9defe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36651636AF9DEFE6,
        GROUP_NAME,
        "count_rust_sys_config_ui_headers_36651636af9defe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36651636af9defe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36651636af9defe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36651636af9defe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36651636af9defe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36651636af9defe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36651636af9defe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36651636af9defe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36651636af9defe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36651636af9defe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36651636af9defe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36651636af9defe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36651636af9defe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36651636af9defe6)]
    fn rust_36651636af9defe6(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36651636af9defe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36651636af9defe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36651636AF9DEFE6,
        GROUP_NAME,
        "count_rust_sys_config_ui_headers_36651636af9defe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36651636af9defe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36651636af9defe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36651636af9defe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36651636af9defe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36651636af9defe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36651636af9defe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36651636af9defe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36651636af9defe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36651636af9defe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36651636af9defe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36651636af9defe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36651636af9defe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36651636af9defe6)]
    fn reference_36651636af9defe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36651636af9defe6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db270f98d157856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DB270F98D157856,
        GROUP_NAME,
        "count_rust_sys_plugins_runtimes_catalog_3db270f98d157856"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3db270f98d157856)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db270f98d157856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db270f98d157856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db270f98d157856)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db270f98d157856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db270f98d157856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db270f98d157856)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db270f98d157856)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db270f98d157856)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db270f98d157856)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db270f98d157856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db270f98d157856)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db270f98d157856)]
    fn rust_3db270f98d157856(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db270f98d157856"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db270f98d157856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB270F98D157856,
        GROUP_NAME,
        "count_rust_sys_plugins_runtimes_catalog_3db270f98d157856"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db270f98d157856)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db270f98d157856)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db270f98d157856)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db270f98d157856)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db270f98d157856)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db270f98d157856)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db270f98d157856)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db270f98d157856)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db270f98d157856)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db270f98d157856)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db270f98d157856)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db270f98d157856)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db270f98d157856)]
    fn reference_3db270f98d157856(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db270f98d157856"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a491815f364651d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A491815F364651D5,
        GROUP_NAME,
        "count_rust_sys_storage_raft_snapshot_a491815f364651d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a491815f364651d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a491815f364651d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a491815f364651d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a491815f364651d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a491815f364651d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a491815f364651d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a491815f364651d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a491815f364651d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a491815f364651d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a491815f364651d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a491815f364651d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a491815f364651d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a491815f364651d5)]
    fn rust_a491815f364651d5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a491815f364651d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a491815f364651d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A491815F364651D5,
        GROUP_NAME,
        "count_rust_sys_storage_raft_snapshot_a491815f364651d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a491815f364651d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a491815f364651d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a491815f364651d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a491815f364651d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a491815f364651d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a491815f364651d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a491815f364651d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a491815f364651d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a491815f364651d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a491815f364651d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a491815f364651d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a491815f364651d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a491815f364651d5)]
    fn reference_a491815f364651d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a491815f364651d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeb948737eb3c34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEB948737EB3C34D,
        GROUP_NAME,
        "count_rust_identity_entity_merge_aeb948737eb3c34d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeb948737eb3c34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeb948737eb3c34d)]
    fn rust_aeb948737eb3c34d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeb948737eb3c34d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeb948737eb3c34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEB948737EB3C34D,
        GROUP_NAME,
        "count_rust_identity_entity_merge_aeb948737eb3c34d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeb948737eb3c34d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeb948737eb3c34d)]
    fn reference_aeb948737eb3c34d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeb948737eb3c34d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e2ba9e943479ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E2BA9E943479FF9,
        GROUP_NAME,
        "count_rust_a_za_z_3e2ba9e943479ff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e2ba9e943479ff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e2ba9e943479ff9)]
    fn rust_3e2ba9e943479ff9(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e2ba9e943479ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e2ba9e943479ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E2BA9E943479FF9,
        GROUP_NAME,
        "count_rust_a_za_z_3e2ba9e943479ff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e2ba9e943479ff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e2ba9e943479ff9)]
    fn reference_3e2ba9e943479ff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e2ba9e943479ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67d73b3d6744bfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67D73B3D6744BFC7,
        GROUP_NAME,
        "count_rust_0_9a_f_6_67d73b3d6744bfc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67d73b3d6744bfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67d73b3d6744bfc7)]
    fn rust_67d73b3d6744bfc7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67d73b3d6744bfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67d73b3d6744bfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67D73B3D6744BFC7,
        GROUP_NAME,
        "count_rust_0_9a_f_6_67d73b3d6744bfc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67d73b3d6744bfc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67d73b3d6744bfc7)]
    fn reference_67d73b3d6744bfc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67d73b3d6744bfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b396e16e5e0b996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B396E16E5E0B996,
        GROUP_NAME,
        "count_rust_errorx_4b396e16e5e0b996"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b396e16e5e0b996)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b396e16e5e0b996)]
    fn rust_4b396e16e5e0b996(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b396e16e5e0b996"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b396e16e5e0b996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B396E16E5E0B996,
        GROUP_NAME,
        "count_rust_errorx_4b396e16e5e0b996"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b396e16e5e0b996)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b396e16e5e0b996)]
    fn reference_4b396e16e5e0b996(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b396e16e5e0b996"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93fbae72e1cd3a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93FBAE72E1CD3A24,
        GROUP_NAME,
        "count_rust_ahttps_93fbae72e1cd3a24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93fbae72e1cd3a24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93fbae72e1cd3a24)]
    fn rust_93fbae72e1cd3a24(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93fbae72e1cd3a24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93fbae72e1cd3a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93FBAE72E1CD3A24,
        GROUP_NAME,
        "count_rust_ahttps_93fbae72e1cd3a24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93fbae72e1cd3a24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93fbae72e1cd3a24)]
    fn reference_93fbae72e1cd3a24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93fbae72e1cd3a24"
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
                criterion::BenchmarkId::new(RUST_1CDFC7C23153734A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cdfc7c23153734a(regime);
                    bencher.iter(|| rust_1cdfc7c23153734a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CDFC7C23153734A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cdfc7c23153734a(regime);
                    bencher.iter(|| reference_1cdfc7c23153734a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_556EF4348CE0E726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_556ef4348ce0e726(regime);
                    bencher.iter(|| rust_556ef4348ce0e726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_556EF4348CE0E726.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_556ef4348ce0e726(regime);
                    bencher.iter(|| reference_556ef4348ce0e726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A81284016E88EF25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a81284016e88ef25(regime);
                    bencher.iter(|| rust_a81284016e88ef25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A81284016E88EF25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a81284016e88ef25(regime);
                    bencher.iter(|| reference_a81284016e88ef25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB03CA88AAA4D93B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb03ca88aaa4d93b(regime);
                    bencher.iter(|| rust_cb03ca88aaa4d93b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB03CA88AAA4D93B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb03ca88aaa4d93b(regime);
                    bencher.iter(|| reference_cb03ca88aaa4d93b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCCBB57E50BC711D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dccbb57e50bc711d(regime);
                    bencher.iter(|| rust_dccbb57e50bc711d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCCBB57E50BC711D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dccbb57e50bc711d(regime);
                    bencher.iter(|| reference_dccbb57e50bc711d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE83B0F57BAA84CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee83b0f57baa84cb(regime);
                    bencher.iter(|| rust_ee83b0f57baa84cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE83B0F57BAA84CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee83b0f57baa84cb(regime);
                    bencher.iter(|| reference_ee83b0f57baa84cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB7B485A6869F8B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb7b485a6869f8b8(regime);
                    bencher.iter(|| rust_bb7b485a6869f8b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB7B485A6869F8B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb7b485a6869f8b8(regime);
                    bencher.iter(|| reference_bb7b485a6869f8b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B51AAAC66EC08DAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b51aaac66ec08dac(regime);
                    bencher.iter(|| rust_b51aaac66ec08dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B51AAAC66EC08DAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b51aaac66ec08dac(regime);
                    bencher.iter(|| reference_b51aaac66ec08dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4604CC905D14E43B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4604cc905d14e43b(regime);
                    bencher.iter(|| rust_4604cc905d14e43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4604CC905D14E43B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4604cc905d14e43b(regime);
                    bencher.iter(|| reference_4604cc905d14e43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9358DA3002F76F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9358da3002f76f3a(regime);
                    bencher.iter(|| rust_9358da3002f76f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9358DA3002F76F3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9358da3002f76f3a(regime);
                    bencher.iter(|| reference_9358da3002f76f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A28112C71C2462B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a28112c71c2462b(regime);
                    bencher.iter(|| rust_9a28112c71c2462b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A28112C71C2462B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a28112c71c2462b(regime);
                    bencher.iter(|| reference_9a28112c71c2462b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFA035961B3A61C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afa035961b3a61c7(regime);
                    bencher.iter(|| rust_afa035961b3a61c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFA035961B3A61C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afa035961b3a61c7(regime);
                    bencher.iter(|| reference_afa035961b3a61c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C543C6B513FAA9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c543c6b513faa9a0(regime);
                    bencher.iter(|| rust_c543c6b513faa9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C543C6B513FAA9A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c543c6b513faa9a0(regime);
                    bencher.iter(|| reference_c543c6b513faa9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0C39CB8CF9DEDF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0c39cb8cf9dedf7(regime);
                    bencher.iter(|| rust_f0c39cb8cf9dedf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0C39CB8CF9DEDF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0c39cb8cf9dedf7(regime);
                    bencher.iter(|| reference_f0c39cb8cf9dedf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DDE84F09C40617C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dde84f09c40617c(regime);
                    bencher.iter(|| rust_2dde84f09c40617c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DDE84F09C40617C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dde84f09c40617c(regime);
                    bencher.iter(|| reference_2dde84f09c40617c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E31BB372C39E353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e31bb372c39e353(regime);
                    bencher.iter(|| rust_7e31bb372c39e353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E31BB372C39E353.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e31bb372c39e353(regime);
                    bencher.iter(|| reference_7e31bb372c39e353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C54C4C031CEA8011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c54c4c031cea8011(regime);
                    bencher.iter(|| rust_c54c4c031cea8011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C54C4C031CEA8011.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c54c4c031cea8011(regime);
                    bencher.iter(|| reference_c54c4c031cea8011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF84C3A70A74D673.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df84c3a70a74d673(regime);
                    bencher.iter(|| rust_df84c3a70a74d673(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF84C3A70A74D673.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df84c3a70a74d673(regime);
                    bencher.iter(|| reference_df84c3a70a74d673(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0C875735D59E005.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0c875735d59e005(regime);
                    bencher.iter(|| rust_c0c875735d59e005(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0C875735D59E005.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0c875735d59e005(regime);
                    bencher.iter(|| reference_c0c875735d59e005(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8D5067527AE7A9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8d5067527ae7a9a(regime);
                    bencher.iter(|| rust_c8d5067527ae7a9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8D5067527AE7A9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8d5067527ae7a9a(regime);
                    bencher.iter(|| reference_c8d5067527ae7a9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA2A72F0F288FC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca2a72f0f288fc4c(regime);
                    bencher.iter(|| rust_ca2a72f0f288fc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA2A72F0F288FC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca2a72f0f288fc4c(regime);
                    bencher.iter(|| reference_ca2a72f0f288fc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_332E5C1FC5891C2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_332e5c1fc5891c2a(regime);
                    bencher.iter(|| rust_332e5c1fc5891c2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_332E5C1FC5891C2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_332e5c1fc5891c2a(regime);
                    bencher.iter(|| reference_332e5c1fc5891c2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5DF92B77617CAA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5df92b77617caa2(regime);
                    bencher.iter(|| rust_f5df92b77617caa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5DF92B77617CAA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5df92b77617caa2(regime);
                    bencher.iter(|| reference_f5df92b77617caa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20083C57BEB983FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20083c57beb983fd(regime);
                    bencher.iter(|| rust_20083c57beb983fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20083C57BEB983FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20083c57beb983fd(regime);
                    bencher.iter(|| reference_20083c57beb983fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36651636AF9DEFE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36651636af9defe6(regime);
                    bencher.iter(|| rust_36651636af9defe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36651636AF9DEFE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36651636af9defe6(regime);
                    bencher.iter(|| reference_36651636af9defe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB270F98D157856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db270f98d157856(regime);
                    bencher.iter(|| rust_3db270f98d157856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB270F98D157856.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db270f98d157856(regime);
                    bencher.iter(|| reference_3db270f98d157856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A491815F364651D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a491815f364651d5(regime);
                    bencher.iter(|| rust_a491815f364651d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A491815F364651D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a491815f364651d5(regime);
                    bencher.iter(|| reference_a491815f364651d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEB948737EB3C34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeb948737eb3c34d(regime);
                    bencher.iter(|| rust_aeb948737eb3c34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEB948737EB3C34D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeb948737eb3c34d(regime);
                    bencher.iter(|| reference_aeb948737eb3c34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E2BA9E943479FF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e2ba9e943479ff9(regime);
                    bencher.iter(|| rust_3e2ba9e943479ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E2BA9E943479FF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e2ba9e943479ff9(regime);
                    bencher.iter(|| reference_3e2ba9e943479ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67D73B3D6744BFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67d73b3d6744bfc7(regime);
                    bencher.iter(|| rust_67d73b3d6744bfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67D73B3D6744BFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67d73b3d6744bfc7(regime);
                    bencher.iter(|| reference_67d73b3d6744bfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B396E16E5E0B996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b396e16e5e0b996(regime);
                    bencher.iter(|| rust_4b396e16e5e0b996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B396E16E5E0B996.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b396e16e5e0b996(regime);
                    bencher.iter(|| reference_4b396e16e5e0b996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93FBAE72E1CD3A24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93fbae72e1cd3a24(regime);
                    bencher.iter(|| rust_93fbae72e1cd3a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93FBAE72E1CD3A24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93fbae72e1cd3a24(regime);
                    bencher.iter(|| reference_93fbae72e1cd3a24(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1CDFC7C23153734A , REFERENCE_1CDFC7C23153734A , RUST_556EF4348CE0E726 , REFERENCE_556EF4348CE0E726 , RUST_A81284016E88EF25 , REFERENCE_A81284016E88EF25 , RUST_CB03CA88AAA4D93B , REFERENCE_CB03CA88AAA4D93B , RUST_DCCBB57E50BC711D , REFERENCE_DCCBB57E50BC711D , RUST_EE83B0F57BAA84CB , REFERENCE_EE83B0F57BAA84CB , RUST_BB7B485A6869F8B8 , REFERENCE_BB7B485A6869F8B8 , RUST_B51AAAC66EC08DAC , REFERENCE_B51AAAC66EC08DAC , RUST_4604CC905D14E43B , REFERENCE_4604CC905D14E43B , RUST_9358DA3002F76F3A , REFERENCE_9358DA3002F76F3A , RUST_9A28112C71C2462B , REFERENCE_9A28112C71C2462B , RUST_AFA035961B3A61C7 , REFERENCE_AFA035961B3A61C7 , RUST_C543C6B513FAA9A0 , REFERENCE_C543C6B513FAA9A0 , RUST_F0C39CB8CF9DEDF7 , REFERENCE_F0C39CB8CF9DEDF7 , RUST_2DDE84F09C40617C , REFERENCE_2DDE84F09C40617C , RUST_7E31BB372C39E353 , REFERENCE_7E31BB372C39E353 , RUST_C54C4C031CEA8011 , REFERENCE_C54C4C031CEA8011 , RUST_DF84C3A70A74D673 , REFERENCE_DF84C3A70A74D673 , RUST_C0C875735D59E005 , REFERENCE_C0C875735D59E005 , RUST_C8D5067527AE7A9A , REFERENCE_C8D5067527AE7A9A , RUST_CA2A72F0F288FC4C , REFERENCE_CA2A72F0F288FC4C , RUST_332E5C1FC5891C2A , REFERENCE_332E5C1FC5891C2A , RUST_F5DF92B77617CAA2 , REFERENCE_F5DF92B77617CAA2 , RUST_20083C57BEB983FD , REFERENCE_20083C57BEB983FD , RUST_36651636AF9DEFE6 , REFERENCE_36651636AF9DEFE6 , RUST_3DB270F98D157856 , REFERENCE_3DB270F98D157856 , RUST_A491815F364651D5 , REFERENCE_A491815F364651D5 , RUST_AEB948737EB3C34D , REFERENCE_AEB948737EB3C34D , RUST_3E2BA9E943479FF9 , REFERENCE_3E2BA9E943479FF9 , RUST_67D73B3D6744BFC7 , REFERENCE_67D73B3D6744BFC7 , RUST_4B396E16E5E0B996 , REFERENCE_4B396E16E5E0B996 , RUST_93FBAE72E1CD3A24 , REFERENCE_93FBAE72E1CD3A24] , } , } ,);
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
