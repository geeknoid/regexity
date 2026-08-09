//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_006";
regexity::regex!(Native0, "(?m)^ {2}Resources:$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?m)^ {2}Resources:$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?m)^Change-Id: (I[0-9a-f]{40})$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?m)^Change-Id: (I[0-9a-f]{40})$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?m)^#(#+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?m)^#(#+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?m)^---[ \\t]*", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?m)^---[ \\t]*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?m:^---\\r?\\n)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?m:^---\\r?\\n)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\b(([0-9]{3,4}p))\\b", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\b(([0-9]{3,4}p))\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\b(bkua_[a-z0-9]{40})\\b", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\b(bkua_[a-z0-9]{40})\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\b[A-Za-z0-9_-]{48,}\\b", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\b[A-Za-z0-9_-]{48,}\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\b[0-9a-fA-F]{32,}\\b", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b[0-9a-fA-F]{32,}\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\b[a-z]{2,}[A-Z][A-Za-z0-9]*\\b", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\b[a-z]{2,}[A-Z][A-Za-z0-9]*\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\b[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}\\b",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\b[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}\\b",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\b[a-f0-9]{40,128}\\b", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\b[a-f0-9]{40,128}\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\beyJ[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\b",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\beyJ[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}\\.[0-9a-z]{9}\\b",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}\\.[0-9a-z]{9}\\b",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[A-Za-z0-9_/\\.-]+$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[A-Za-z0-9_/\\.-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[a-z]+[0-9]+$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[a-z]+[0-9]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "0+$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "0+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, " +$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, " +$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\\.[0-9]+$",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\\.[0-9]+$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "line ([1-9][0-9]*) failed$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "line ([1-9][0-9]*) failed$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\\\([A-Za-z@]+) $", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\\\([A-Za-z@]+) $", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\x1b\\[([0-9]*)D$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\x1b\\[([0-9]*)D$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "-[0-9a-f]{8}$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "-[0-9a-f]{8}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "cpu[0-9]{1,2}_time$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "cpu[0-9]{1,2}_time$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 16534usize,
        id: "7eeb57b11885b583",
        pattern: "(?m)^ {2}Resources:$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L20",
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
        index: 16195usize,
        id: "b133421b719a546c",
        pattern: "(?m)^Change-Id: (I[0-9a-f]{40})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/build/blob/f316b62ccb11623e56a33090cde1561fb2478334/internal/relui/workflows.go#L1063",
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
        index: 1661usize,
        id: "d4b414ae312d2734",
        pattern: "(?m)^#(#+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/gendocs/gendocs.go",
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
        index: 1668usize,
        id: "91f56dde6c4b3799",
        pattern: "(?m)^---[ \\t]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/release/v2/util/manifest.go",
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
        index: 1701usize,
        id: "b971ca4cc48868d4",
        pattern: "(?m:^---\\r?\\n)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/iac/scanners/kubernetes/parser/parser.go",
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
        index: 15904usize,
        id: "cc80831f76aff216",
        pattern: "\\b(([0-9]{3,4}p))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L25",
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
        index: 15764usize,
        id: "e536dc4d9c45a778",
        pattern: "\\b(bkua_[a-z0-9]{40})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/buildkite/v2/buildkite.go#L27",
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
        index: 16393usize,
        id: "43bbbb7c24a8e97b",
        pattern: "\\b[A-Za-z0-9_-]{48,}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L40",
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
        index: 16391usize,
        id: "7c9120c9b943436a",
        pattern: "\\b[0-9a-fA-F]{32,}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L38",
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
        index: 16690usize,
        id: "e958988df25b7b39",
        pattern: "\\b[a-z]{2,}[A-Z][A-Za-z0-9]*\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L68",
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
        index: 16385usize,
        id: "f9c69af95269f956",
        pattern: "\\b[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L32",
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
        index: 7834usize,
        id: "0656986e13767660",
        pattern: "\\b[a-f0-9]{40,128}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fluxcd/flux2/blob/da2d22d3690191a315822612085f424e4133b06a/internal/utils/hex.go",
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
        index: 16390usize,
        id: "f7f7dfc5960c7d16",
        pattern: "\\beyJ[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L37",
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
        index: 16434usize,
        id: "baed11a5dfa6025f",
        pattern: "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L193",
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
        index: 16435usize,
        id: "6eb59864698987e3",
        pattern: "\\bglpat-[0-9a-zA-Z_-]{27,300}\\.[0-9a-z]{2}\\.[0-9a-z]{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L212",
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
        index: 5583usize,
        id: "cb4d9c696a1f3741",
        pattern: "[A-Za-z0-9_/\\.-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/arn/arn.go",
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
        index: 6198usize,
        id: "5405e33fd0106579",
        pattern: "[a-z]+[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mailchimp/chimp_api.go",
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
        index: 16448usize,
        id: "4e235c181d134cb8",
        pattern: "0+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aiven/aiven-operator/blob/7aaa656c3f34dd2c7caa627a0ead1882cfcaaa5d/generators/docs/generator.go#L652",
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
        index: 15942usize,
        id: "c38b6c17ce92f548",
        pattern: " +$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ejfkdev/udf/blob/55a257ef902ddc4af46420c51844f8d1e96a1357/diskkit/filesystem/fat12/directoryentry.go#L221",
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
        index: 5515usize,
        id: "ec31def36f790873",
        pattern: "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\\.[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/docs/debugging/xl-meta/main.go",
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
        index: 13515usize,
        id: "c1f55d24ce21f87e",
        pattern: "line ([1-9][0-9]*) failed$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/util/iptables/iptables.go",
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
        index: 16646usize,
        id: "237e567512b81be7",
        pattern: "\\\\([A-Za-z@]+) $",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L156",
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
        index: 8411usize,
        id: "49bab82712e2cf62",
        pattern: "\\x1b\\[([0-9]*)D$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 16676usize,
        id: "75cf2f588a3cc670",
        pattern: "-[0-9a-f]{8}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/sybra/review/handler.go#L2018",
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
        index: 13170usize,
        id: "7c61fd3c4e5810c0",
        pattern: "cpu[0-9]{1,2}_time$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/openstack/openstack.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_7eeb57b11885b583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EEB57B11885B583,
        GROUP_NAME,
        "count_rust_m_2_resources_7eeb57b11885b583"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eeb57b11885b583)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eeb57b11885b583)]
    fn rust_7eeb57b11885b583(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eeb57b11885b583"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eeb57b11885b583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EEB57B11885B583,
        GROUP_NAME,
        "count_rust_m_2_resources_7eeb57b11885b583"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eeb57b11885b583)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eeb57b11885b583)]
    fn reference_7eeb57b11885b583(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eeb57b11885b583"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b133421b719a546c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B133421B719A546C,
        GROUP_NAME,
        "count_rust_m_change_id_i_b133421b719a546c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b133421b719a546c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b133421b719a546c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b133421b719a546c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b133421b719a546c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b133421b719a546c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b133421b719a546c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b133421b719a546c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b133421b719a546c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b133421b719a546c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b133421b719a546c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b133421b719a546c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b133421b719a546c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b133421b719a546c)]
    fn rust_b133421b719a546c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b133421b719a546c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b133421b719a546c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B133421B719A546C,
        GROUP_NAME,
        "count_rust_m_change_id_i_b133421b719a546c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b133421b719a546c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b133421b719a546c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b133421b719a546c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b133421b719a546c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b133421b719a546c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b133421b719a546c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b133421b719a546c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b133421b719a546c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b133421b719a546c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b133421b719a546c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b133421b719a546c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b133421b719a546c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b133421b719a546c)]
    fn reference_b133421b719a546c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b133421b719a546c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4b414ae312d2734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D4B414AE312D2734, GROUP_NAME, "count_rust_m_d4b414ae312d2734")]
    #[bench::empty(args = (0usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4b414ae312d2734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4b414ae312d2734)]
    fn rust_d4b414ae312d2734(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4b414ae312d2734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4b414ae312d2734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4B414AE312D2734,
        GROUP_NAME,
        "count_rust_m_d4b414ae312d2734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4b414ae312d2734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4b414ae312d2734)]
    fn reference_d4b414ae312d2734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4b414ae312d2734"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91f56dde6c4b3799(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_91F56DDE6C4B3799, GROUP_NAME, "count_rust_m_t_91f56dde6c4b3799")]
    #[bench::empty(args = (0usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91f56dde6c4b3799)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91f56dde6c4b3799)]
    fn rust_91f56dde6c4b3799(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91f56dde6c4b3799"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91f56dde6c4b3799(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91F56DDE6C4B3799,
        GROUP_NAME,
        "count_rust_m_t_91f56dde6c4b3799"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91f56dde6c4b3799)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91f56dde6c4b3799)]
    fn reference_91f56dde6c4b3799(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91f56dde6c4b3799"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b971ca4cc48868d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B971CA4CC48868D4, GROUP_NAME, "count_rust_m_r_n_b971ca4cc48868d4")]
    #[bench::empty(args = (0usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b971ca4cc48868d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b971ca4cc48868d4)]
    fn rust_b971ca4cc48868d4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b971ca4cc48868d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b971ca4cc48868d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B971CA4CC48868D4,
        GROUP_NAME,
        "count_rust_m_r_n_b971ca4cc48868d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b971ca4cc48868d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b971ca4cc48868d4)]
    fn reference_b971ca4cc48868d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b971ca4cc48868d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc80831f76aff216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC80831F76AFF216,
        GROUP_NAME,
        "count_rust_b_0_9_3_cc80831f76aff216"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc80831f76aff216)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc80831f76aff216)]
    fn rust_cc80831f76aff216(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc80831f76aff216"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc80831f76aff216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC80831F76AFF216,
        GROUP_NAME,
        "count_rust_b_0_9_3_cc80831f76aff216"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc80831f76aff216)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc80831f76aff216)]
    fn reference_cc80831f76aff216(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc80831f76aff216"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e536dc4d9c45a778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E536DC4D9C45A778,
        GROUP_NAME,
        "count_rust_b_bkua_a_z0_e536dc4d9c45a778"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e536dc4d9c45a778)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e536dc4d9c45a778)]
    fn rust_e536dc4d9c45a778(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e536dc4d9c45a778"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e536dc4d9c45a778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E536DC4D9C45A778,
        GROUP_NAME,
        "count_rust_b_bkua_a_z0_e536dc4d9c45a778"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e536dc4d9c45a778)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e536dc4d9c45a778)]
    fn reference_e536dc4d9c45a778(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e536dc4d9c45a778"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43bbbb7c24a8e97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43BBBB7C24A8E97B,
        GROUP_NAME,
        "count_rust_b_a_za_z0_43bbbb7c24a8e97b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43bbbb7c24a8e97b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43bbbb7c24a8e97b)]
    fn rust_43bbbb7c24a8e97b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43bbbb7c24a8e97b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43bbbb7c24a8e97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43BBBB7C24A8E97B,
        GROUP_NAME,
        "count_rust_b_a_za_z0_43bbbb7c24a8e97b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43bbbb7c24a8e97b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43bbbb7c24a8e97b)]
    fn reference_43bbbb7c24a8e97b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43bbbb7c24a8e97b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c9120c9b943436a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C9120C9B943436A,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_7c9120c9b943436a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c9120c9b943436a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c9120c9b943436a)]
    fn rust_7c9120c9b943436a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c9120c9b943436a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c9120c9b943436a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C9120C9B943436A,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_7c9120c9b943436a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c9120c9b943436a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c9120c9b943436a)]
    fn reference_7c9120c9b943436a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c9120c9b943436a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e958988df25b7b39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E958988DF25B7B39,
        GROUP_NAME,
        "count_rust_b_a_z_2_e958988df25b7b39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e958988df25b7b39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e958988df25b7b39)]
    fn rust_e958988df25b7b39(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e958988df25b7b39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e958988df25b7b39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E958988DF25B7B39,
        GROUP_NAME,
        "count_rust_b_a_z_2_e958988df25b7b39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e958988df25b7b39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e958988df25b7b39)]
    fn reference_e958988df25b7b39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e958988df25b7b39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9c69af95269f956(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9C69AF95269F956,
        GROUP_NAME,
        "count_rust_b_a_za_z0_f9c69af95269f956"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9c69af95269f956)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9c69af95269f956)]
    fn rust_f9c69af95269f956(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9c69af95269f956"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9c69af95269f956(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9C69AF95269F956,
        GROUP_NAME,
        "count_rust_b_a_za_z0_f9c69af95269f956"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9c69af95269f956)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9c69af95269f956)]
    fn reference_f9c69af95269f956(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9c69af95269f956"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0656986e13767660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0656986E13767660,
        GROUP_NAME,
        "count_rust_b_a_f0_9_0656986e13767660"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0656986e13767660)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0656986e13767660)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0656986e13767660)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0656986e13767660)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0656986e13767660)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0656986e13767660)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0656986e13767660)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0656986e13767660)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0656986e13767660)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0656986e13767660)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0656986e13767660)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0656986e13767660)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0656986e13767660)]
    fn rust_0656986e13767660(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0656986e13767660"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0656986e13767660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0656986E13767660,
        GROUP_NAME,
        "count_rust_b_a_f0_9_0656986e13767660"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0656986e13767660)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0656986e13767660)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0656986e13767660)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0656986e13767660)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0656986e13767660)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0656986e13767660)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0656986e13767660)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0656986e13767660)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0656986e13767660)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0656986e13767660)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0656986e13767660)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0656986e13767660)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0656986e13767660)]
    fn reference_0656986e13767660(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0656986e13767660"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7f7dfc5960c7d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7F7DFC5960C7D16,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_f7f7dfc5960c7d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7f7dfc5960c7d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7f7dfc5960c7d16)]
    fn rust_f7f7dfc5960c7d16(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7f7dfc5960c7d16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7f7dfc5960c7d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7F7DFC5960C7D16,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_f7f7dfc5960c7d16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7f7dfc5960c7d16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7f7dfc5960c7d16)]
    fn reference_f7f7dfc5960c7d16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7f7dfc5960c7d16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baed11a5dfa6025f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAED11A5DFA6025F,
        GROUP_NAME,
        "count_rust_bglpat_0_9a_za_baed11a5dfa6025f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baed11a5dfa6025f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baed11a5dfa6025f)]
    fn rust_baed11a5dfa6025f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baed11a5dfa6025f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baed11a5dfa6025f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAED11A5DFA6025F,
        GROUP_NAME,
        "count_rust_bglpat_0_9a_za_baed11a5dfa6025f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baed11a5dfa6025f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baed11a5dfa6025f)]
    fn reference_baed11a5dfa6025f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baed11a5dfa6025f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6eb59864698987e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EB59864698987E3,
        GROUP_NAME,
        "count_rust_bglpat_0_9a_za_6eb59864698987e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6eb59864698987e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6eb59864698987e3)]
    fn rust_6eb59864698987e3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6eb59864698987e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6eb59864698987e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EB59864698987E3,
        GROUP_NAME,
        "count_rust_bglpat_0_9a_za_6eb59864698987e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6eb59864698987e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6eb59864698987e3)]
    fn reference_6eb59864698987e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6eb59864698987e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb4d9c696a1f3741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB4D9C696A1F3741,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cb4d9c696a1f3741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb4d9c696a1f3741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb4d9c696a1f3741)]
    fn rust_cb4d9c696a1f3741(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb4d9c696a1f3741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb4d9c696a1f3741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB4D9C696A1F3741,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cb4d9c696a1f3741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb4d9c696a1f3741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb4d9c696a1f3741)]
    fn reference_cb4d9c696a1f3741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb4d9c696a1f3741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5405e33fd0106579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5405E33FD0106579,
        GROUP_NAME,
        "count_rust_a_z_0_9_5405e33fd0106579"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5405e33fd0106579)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5405e33fd0106579)]
    fn rust_5405e33fd0106579(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5405e33fd0106579"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5405e33fd0106579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5405E33FD0106579,
        GROUP_NAME,
        "count_rust_a_z_0_9_5405e33fd0106579"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5405e33fd0106579)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5405e33fd0106579)]
    fn reference_5405e33fd0106579(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5405e33fd0106579"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e235c181d134cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E235C181D134CB8, GROUP_NAME, "count_rust_0_4e235c181d134cb8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e235c181d134cb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e235c181d134cb8)]
    fn rust_4e235c181d134cb8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e235c181d134cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e235c181d134cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E235C181D134CB8,
        GROUP_NAME,
        "count_rust_0_4e235c181d134cb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e235c181d134cb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e235c181d134cb8)]
    fn reference_4e235c181d134cb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e235c181d134cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c38b6c17ce92f548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C38B6C17CE92F548,
        GROUP_NAME,
        "count_rust_pattern_c38b6c17ce92f548"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c38b6c17ce92f548)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c38b6c17ce92f548)]
    fn rust_c38b6c17ce92f548(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c38b6c17ce92f548"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c38b6c17ce92f548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C38B6C17CE92F548,
        GROUP_NAME,
        "count_rust_pattern_c38b6c17ce92f548"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c38b6c17ce92f548)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c38b6c17ce92f548)]
    fn reference_c38b6c17ce92f548(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c38b6c17ce92f548"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec31def36f790873(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC31DEF36F790873,
        GROUP_NAME,
        "count_rust_0_9a_f_8_ec31def36f790873"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec31def36f790873)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec31def36f790873)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec31def36f790873)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec31def36f790873)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec31def36f790873)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec31def36f790873)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec31def36f790873)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec31def36f790873)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec31def36f790873)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec31def36f790873)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec31def36f790873)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec31def36f790873)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec31def36f790873)]
    fn rust_ec31def36f790873(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec31def36f790873"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec31def36f790873(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC31DEF36F790873,
        GROUP_NAME,
        "count_rust_0_9a_f_8_ec31def36f790873"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec31def36f790873)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec31def36f790873)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec31def36f790873)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec31def36f790873)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec31def36f790873)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec31def36f790873)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec31def36f790873)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec31def36f790873)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec31def36f790873)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec31def36f790873)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec31def36f790873)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec31def36f790873)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec31def36f790873)]
    fn reference_ec31def36f790873(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec31def36f790873"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1f55d24ce21f87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1F55D24CE21F87E,
        GROUP_NAME,
        "count_rust_line_1_9_0_c1f55d24ce21f87e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1f55d24ce21f87e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1f55d24ce21f87e)]
    fn rust_c1f55d24ce21f87e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1f55d24ce21f87e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1f55d24ce21f87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1F55D24CE21F87E,
        GROUP_NAME,
        "count_rust_line_1_9_0_c1f55d24ce21f87e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1f55d24ce21f87e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1f55d24ce21f87e)]
    fn reference_c1f55d24ce21f87e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1f55d24ce21f87e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_237e567512b81be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_237E567512B81BE7,
        GROUP_NAME,
        "count_rust_a_za_z_237e567512b81be7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_237e567512b81be7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_237e567512b81be7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_237e567512b81be7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_237e567512b81be7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_237e567512b81be7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_237e567512b81be7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_237e567512b81be7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_237e567512b81be7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_237e567512b81be7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_237e567512b81be7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_237e567512b81be7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_237e567512b81be7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_237e567512b81be7)]
    fn rust_237e567512b81be7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_237e567512b81be7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_237e567512b81be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_237E567512B81BE7,
        GROUP_NAME,
        "count_rust_a_za_z_237e567512b81be7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_237e567512b81be7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_237e567512b81be7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_237e567512b81be7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_237e567512b81be7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_237e567512b81be7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_237e567512b81be7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_237e567512b81be7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_237e567512b81be7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_237e567512b81be7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_237e567512b81be7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_237e567512b81be7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_237e567512b81be7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_237e567512b81be7)]
    fn reference_237e567512b81be7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_237e567512b81be7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49bab82712e2cf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49BAB82712E2CF62,
        GROUP_NAME,
        "count_rust_x1b_0_9_d_49bab82712e2cf62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49bab82712e2cf62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49bab82712e2cf62)]
    fn rust_49bab82712e2cf62(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49bab82712e2cf62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49bab82712e2cf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49BAB82712E2CF62,
        GROUP_NAME,
        "count_rust_x1b_0_9_d_49bab82712e2cf62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49bab82712e2cf62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49bab82712e2cf62)]
    fn reference_49bab82712e2cf62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49bab82712e2cf62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75cf2f588a3cc670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75CF2F588A3CC670,
        GROUP_NAME,
        "count_rust_0_9a_f_8_75cf2f588a3cc670"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75cf2f588a3cc670)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75cf2f588a3cc670)]
    fn rust_75cf2f588a3cc670(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75cf2f588a3cc670"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75cf2f588a3cc670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75CF2F588A3CC670,
        GROUP_NAME,
        "count_rust_0_9a_f_8_75cf2f588a3cc670"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75cf2f588a3cc670)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75cf2f588a3cc670)]
    fn reference_75cf2f588a3cc670(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75cf2f588a3cc670"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c61fd3c4e5810c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C61FD3C4E5810C0,
        GROUP_NAME,
        "count_rust_cpu_0_9_1_7c61fd3c4e5810c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c61fd3c4e5810c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c61fd3c4e5810c0)]
    fn rust_7c61fd3c4e5810c0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c61fd3c4e5810c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c61fd3c4e5810c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C61FD3C4E5810C0,
        GROUP_NAME,
        "count_rust_cpu_0_9_1_7c61fd3c4e5810c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c61fd3c4e5810c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c61fd3c4e5810c0)]
    fn reference_7c61fd3c4e5810c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c61fd3c4e5810c0"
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
                criterion::BenchmarkId::new(RUST_7EEB57B11885B583.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eeb57b11885b583(regime);
                    bencher.iter(|| rust_7eeb57b11885b583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EEB57B11885B583.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eeb57b11885b583(regime);
                    bencher.iter(|| reference_7eeb57b11885b583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B133421B719A546C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b133421b719a546c(regime);
                    bencher.iter(|| rust_b133421b719a546c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B133421B719A546C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b133421b719a546c(regime);
                    bencher.iter(|| reference_b133421b719a546c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4B414AE312D2734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4b414ae312d2734(regime);
                    bencher.iter(|| rust_d4b414ae312d2734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4B414AE312D2734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4b414ae312d2734(regime);
                    bencher.iter(|| reference_d4b414ae312d2734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91F56DDE6C4B3799.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91f56dde6c4b3799(regime);
                    bencher.iter(|| rust_91f56dde6c4b3799(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91F56DDE6C4B3799.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91f56dde6c4b3799(regime);
                    bencher.iter(|| reference_91f56dde6c4b3799(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B971CA4CC48868D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b971ca4cc48868d4(regime);
                    bencher.iter(|| rust_b971ca4cc48868d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B971CA4CC48868D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b971ca4cc48868d4(regime);
                    bencher.iter(|| reference_b971ca4cc48868d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC80831F76AFF216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc80831f76aff216(regime);
                    bencher.iter(|| rust_cc80831f76aff216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC80831F76AFF216.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc80831f76aff216(regime);
                    bencher.iter(|| reference_cc80831f76aff216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E536DC4D9C45A778.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e536dc4d9c45a778(regime);
                    bencher.iter(|| rust_e536dc4d9c45a778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E536DC4D9C45A778.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e536dc4d9c45a778(regime);
                    bencher.iter(|| reference_e536dc4d9c45a778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43BBBB7C24A8E97B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43bbbb7c24a8e97b(regime);
                    bencher.iter(|| rust_43bbbb7c24a8e97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43BBBB7C24A8E97B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43bbbb7c24a8e97b(regime);
                    bencher.iter(|| reference_43bbbb7c24a8e97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C9120C9B943436A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c9120c9b943436a(regime);
                    bencher.iter(|| rust_7c9120c9b943436a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C9120C9B943436A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c9120c9b943436a(regime);
                    bencher.iter(|| reference_7c9120c9b943436a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E958988DF25B7B39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e958988df25b7b39(regime);
                    bencher.iter(|| rust_e958988df25b7b39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E958988DF25B7B39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e958988df25b7b39(regime);
                    bencher.iter(|| reference_e958988df25b7b39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9C69AF95269F956.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9c69af95269f956(regime);
                    bencher.iter(|| rust_f9c69af95269f956(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9C69AF95269F956.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9c69af95269f956(regime);
                    bencher.iter(|| reference_f9c69af95269f956(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0656986E13767660.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0656986e13767660(regime);
                    bencher.iter(|| rust_0656986e13767660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0656986E13767660.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0656986e13767660(regime);
                    bencher.iter(|| reference_0656986e13767660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7F7DFC5960C7D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7f7dfc5960c7d16(regime);
                    bencher.iter(|| rust_f7f7dfc5960c7d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7F7DFC5960C7D16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7f7dfc5960c7d16(regime);
                    bencher.iter(|| reference_f7f7dfc5960c7d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAED11A5DFA6025F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baed11a5dfa6025f(regime);
                    bencher.iter(|| rust_baed11a5dfa6025f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAED11A5DFA6025F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baed11a5dfa6025f(regime);
                    bencher.iter(|| reference_baed11a5dfa6025f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EB59864698987E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6eb59864698987e3(regime);
                    bencher.iter(|| rust_6eb59864698987e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EB59864698987E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6eb59864698987e3(regime);
                    bencher.iter(|| reference_6eb59864698987e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB4D9C696A1F3741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb4d9c696a1f3741(regime);
                    bencher.iter(|| rust_cb4d9c696a1f3741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB4D9C696A1F3741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb4d9c696a1f3741(regime);
                    bencher.iter(|| reference_cb4d9c696a1f3741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5405E33FD0106579.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5405e33fd0106579(regime);
                    bencher.iter(|| rust_5405e33fd0106579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5405E33FD0106579.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5405e33fd0106579(regime);
                    bencher.iter(|| reference_5405e33fd0106579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E235C181D134CB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e235c181d134cb8(regime);
                    bencher.iter(|| rust_4e235c181d134cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E235C181D134CB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e235c181d134cb8(regime);
                    bencher.iter(|| reference_4e235c181d134cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C38B6C17CE92F548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c38b6c17ce92f548(regime);
                    bencher.iter(|| rust_c38b6c17ce92f548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C38B6C17CE92F548.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c38b6c17ce92f548(regime);
                    bencher.iter(|| reference_c38b6c17ce92f548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC31DEF36F790873.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec31def36f790873(regime);
                    bencher.iter(|| rust_ec31def36f790873(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC31DEF36F790873.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec31def36f790873(regime);
                    bencher.iter(|| reference_ec31def36f790873(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1F55D24CE21F87E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1f55d24ce21f87e(regime);
                    bencher.iter(|| rust_c1f55d24ce21f87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1F55D24CE21F87E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1f55d24ce21f87e(regime);
                    bencher.iter(|| reference_c1f55d24ce21f87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_237E567512B81BE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_237e567512b81be7(regime);
                    bencher.iter(|| rust_237e567512b81be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_237E567512B81BE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_237e567512b81be7(regime);
                    bencher.iter(|| reference_237e567512b81be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49BAB82712E2CF62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49bab82712e2cf62(regime);
                    bencher.iter(|| rust_49bab82712e2cf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49BAB82712E2CF62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49bab82712e2cf62(regime);
                    bencher.iter(|| reference_49bab82712e2cf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75CF2F588A3CC670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75cf2f588a3cc670(regime);
                    bencher.iter(|| rust_75cf2f588a3cc670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75CF2F588A3CC670.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75cf2f588a3cc670(regime);
                    bencher.iter(|| reference_75cf2f588a3cc670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C61FD3C4E5810C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c61fd3c4e5810c0(regime);
                    bencher.iter(|| rust_7c61fd3c4e5810c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C61FD3C4E5810C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c61fd3c4e5810c0(regime);
                    bencher.iter(|| reference_7c61fd3c4e5810c0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7EEB57B11885B583 , REFERENCE_7EEB57B11885B583 , RUST_B133421B719A546C , REFERENCE_B133421B719A546C , RUST_D4B414AE312D2734 , REFERENCE_D4B414AE312D2734 , RUST_91F56DDE6C4B3799 , REFERENCE_91F56DDE6C4B3799 , RUST_B971CA4CC48868D4 , REFERENCE_B971CA4CC48868D4 , RUST_CC80831F76AFF216 , REFERENCE_CC80831F76AFF216 , RUST_E536DC4D9C45A778 , REFERENCE_E536DC4D9C45A778 , RUST_43BBBB7C24A8E97B , REFERENCE_43BBBB7C24A8E97B , RUST_7C9120C9B943436A , REFERENCE_7C9120C9B943436A , RUST_E958988DF25B7B39 , REFERENCE_E958988DF25B7B39 , RUST_F9C69AF95269F956 , REFERENCE_F9C69AF95269F956 , RUST_0656986E13767660 , REFERENCE_0656986E13767660 , RUST_F7F7DFC5960C7D16 , REFERENCE_F7F7DFC5960C7D16 , RUST_BAED11A5DFA6025F , REFERENCE_BAED11A5DFA6025F , RUST_6EB59864698987E3 , REFERENCE_6EB59864698987E3 , RUST_CB4D9C696A1F3741 , REFERENCE_CB4D9C696A1F3741 , RUST_5405E33FD0106579 , REFERENCE_5405E33FD0106579 , RUST_4E235C181D134CB8 , REFERENCE_4E235C181D134CB8 , RUST_C38B6C17CE92F548 , REFERENCE_C38B6C17CE92F548 , RUST_EC31DEF36F790873 , REFERENCE_EC31DEF36F790873 , RUST_C1F55D24CE21F87E , REFERENCE_C1F55D24CE21F87E , RUST_237E567512B81BE7 , REFERENCE_237E567512B81BE7 , RUST_49BAB82712E2CF62 , REFERENCE_49BAB82712E2CF62 , RUST_75CF2F588A3CC670 , REFERENCE_75CF2F588A3CC670 , RUST_7C61FD3C4E5810C0 , REFERENCE_7C61FD3C4E5810C0] , } , } ,);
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
