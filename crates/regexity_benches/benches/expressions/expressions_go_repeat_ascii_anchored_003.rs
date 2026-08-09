//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_003";
regexity::regex!(Native0, "^[0-9A-Fa-f]{7,}$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9A-Fa-f]{7,}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-zA-Z0-9=/+_-]+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-zA-Z0-9=/+_-]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[0-9a-z]+$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[0-9a-z]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z0-9._-]+$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9._-]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-zA-Z]+[0-9]+$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-zA-Z]+[0-9]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-z]+[a-z\\-]*$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-z]+[a-z\\-]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9]+%?$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9]+%?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-z0-9_-]+\\.zip$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-z0-9_-]+\\.zip$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-z]+/\\*$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-z]+/\\*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[0-9A-Z]+\\.[0-9]", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[0-9A-Z]+\\.[0-9]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z]+=[\"']", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z]+=[\"']", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9]+-[0-9]+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9]+-[0-9]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9]+\\.[0-9]+$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9]+\\.[0-9]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+\\.ts\\.net\\.?$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+\\.ts\\.net\\.?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[A-Za-z0-9._-]{1,64}$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[A-Za-z0-9._-]{1,64}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-zA-Z0-9_]{1,128}$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-zA-Z0-9_]{1,128}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z0-9._-]{1,16}$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z0-9._-]{1,16}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z0-9-*]{1,128}$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z0-9-*]{1,128}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[0-9a-f]{4,40}$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[0-9a-f]{4,40}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9a-f]{5,40}$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9a-f]{5,40}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-zA-Z0-9-_~/]{1,128}$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z0-9-_~/]{1,128}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[0-9a-f]{32}$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[0-9a-f]{32}$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-zA-Z0-9-]{1,128}$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-zA-Z0-9-]{1,128}$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-zA-Z0-9_-]{1,128}$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-zA-Z0-9_-]{1,128}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A[a-f0-9]{7,64}\\z", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A[a-f0-9]{7,64}\\z", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[a-f0-9]{12}$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[a-f0-9]{12}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[0-9A-Fa-f]{40}$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[0-9A-Fa-f]{40}$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[0-9a-f]{4,64}$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[0-9a-f]{4,64}$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[A-Za-z0-9]{1,16}$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[A-Za-z0-9]{1,16}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[0-9]{4,8}$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[0-9]{4,8}$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[0-9]{3}$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[0-9]{3}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9]{7,15}$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9]{7,15}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11031usize,
        id: "d2c1f3a6ad3ffaa2",
        pattern: "^[0-9A-Fa-f]{7,}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/git.go",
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
        index: 11508usize,
        id: "d54b58c2f3786043",
        pattern: "^[a-zA-Z0-9=/+_-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/vault/identity_store_structs.go",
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
        index: 16413usize,
        id: "da8c997ce6c91cdc",
        pattern: "^[0-9a-z]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gastownhall/beads/blob/71377f276968b452ee607177637970a4ff888584/cmd/bd/doctor/integrity.go#L803",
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
        index: 11507usize,
        id: "f0718bdeb4d675ea",
        pattern: "^[a-zA-Z0-9._-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/chart/v3/util/create.go",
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
        index: 16054usize,
        id: "7240f27162e814a5",
        pattern: "^[a-zA-Z]+[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jonhadfield/azwaf/blob/93677a2e762fd0cc44205d3eec6ed17e28ade9a2/policy/custom_rules.go#L592",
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
        index: 11623usize,
        id: "add1012138dca413",
        pattern: "^[a-z]+[a-z\\-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/util/sanity/cmd_sanity.go",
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
        index: 11045usize,
        id: "ee0efc125d61413c",
        pattern: "^[0-9]+%?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/create/create_pdb.go",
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
        index: 11472usize,
        id: "1b9b59418dc98a2b",
        pattern: "^[a-z0-9_-]+\\.zip$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/apis/backup_create.go",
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
        index: 11619usize,
        id: "f6ced493179deabb",
        pattern: "^[a-z]+/\\*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/context/upload/upload.go",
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
        index: 16152usize,
        id: "5c47abc505af0642",
        pattern: "^[0-9A-Z]+\\.[0-9]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Pavanmm1762/Task-management/blob/ccaa032d5c40f7afda8e6726237f2a6c0a16bc93/pkg/mod/golang.org/x/arch@v0.3.0/ppc64/ppc64spec/spec.go#L154",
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
        index: 11193usize,
        id: "665e9176e28156cc",
        pattern: "^[A-Za-z]+=[\"']",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 11048usize,
        id: "85875ab7fa4c5176",
        pattern: "^[0-9]+-[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/cmd/geth/chaincmd.go",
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
        index: 11055usize,
        id: "df030c5931eac19d",
        pattern: "^[0-9]+\\.[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/x/map_json.go",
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
        index: 11493usize,
        id: "c8f9eca68003ec9c",
        pattern: "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+\\.ts\\.net\\.?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/k8s-operator/operator.go",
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
        index: 15934usize,
        id: "139c146df707d734",
        pattern: "^[A-Za-z0-9._-]{1,64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rpickz/jarvix/blob/aaff72a9bcb477235ce58828ee09393d9c4e6d90/internal/routine/launch.go#L400",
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
        index: 11543usize,
        id: "17d8bfb0c3d600b8",
        pattern: "^[a-zA-Z0-9_]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/structs.go",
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
        index: 16041usize,
        id: "22d866979cd4e6b5",
        pattern: "^[A-Za-z0-9._-]{1,16}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LIghtJUNction/api.lmm.best/blob/acee4f3aaaeb9acce0e9bef67608a9b524e3e408/apps/api-go/controller/topup.go#L617",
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
        index: 11487usize,
        id: "24de920ab6b901f6",
        pattern: "^[a-zA-Z0-9-*]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/acl/policy.go",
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
        index: 11097usize,
        id: "2bc710f8a94cd369",
        pattern: "^[0-9a-f]{4,40}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/object_format.go",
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
        index: 11101usize,
        id: "339d6717436c87f0",
        pattern: "^[0-9a-f]{5,40}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/client.go",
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
        index: 11500usize,
        id: "37bcc0ec0c4b900e",
        pattern: "^[a-zA-Z0-9-_~/]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/variables.go",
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
        index: 11096usize,
        id: "40a0d46b5edba324",
        pattern: "^[0-9a-f]{32}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/internetarchive/internetarchive.go",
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
        index: 11494usize,
        id: "5d54d1ce5ddc224e",
        pattern: "^[a-zA-Z0-9-]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/acl.go",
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
        index: 16473usize,
        id: "6304b046e9c19b17",
        pattern: "^[a-zA-Z0-9_-]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rasorp/attila/blob/f9b870665d7afb32ce0e91b029ba9ba6b3badfd9/internal/domain/namespace.go#L67",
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
        index: 7137usize,
        id: "644f1be9593569b5",
        pattern: "\\A[a-f0-9]{7,64}\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/browse/browse.go",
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
        index: 16125usize,
        id: "6e49fc60a0e120a6",
        pattern: "^[a-f0-9]{12}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ehrlich-b/wingthing/blob/4ce3c12dffd0f86f0bdd00f2b957401cbe678317/internal/promptmgr/store.go#L24",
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
        index: 11029usize,
        id: "715b8f8e83b1060d",
        pattern: "^[0-9A-Fa-f]{40}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/git.go",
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
        index: 11098usize,
        id: "71a6d50a7a8eefaf",
        pattern: "^[0-9a-f]{4,64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/object_format.go",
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
        index: 16588usize,
        id: "71dc34320b76890f",
        pattern: "^[A-Za-z0-9]{1,16}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fatal10110/acis_golang/blob/8e76d3d6f56f7d797bdcf13b4fbebde21ec79f55/internal/gameserver/data/manager/roster.go#L25",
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
        index: 15932usize,
        id: "8243605d2fd120e1",
        pattern: "^[0-9]{4,8}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ericfisherdev/nestova/blob/6007ae5bb92692fb7d95c4d75e16c88a2f069c67/internal/auth/app/pin.go#L17",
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
        index: 11070usize,
        id: "94582778ec1b8848",
        pattern: "^[0-9]{3}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/util/net/http.go",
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
        index: 16577usize,
        id: "94df5b97bb3de3c0",
        pattern: "^[0-9]{7,15}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/stktyagi/Sat-app-26/blob/2a13ef26501258ce9c9f779fa320e7ae41e2a27c/backend/internal/handlers/me.go#L14",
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
    fn setup_rust_d2c1f3a6ad3ffaa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2C1F3A6AD3FFAA2,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_d2c1f3a6ad3ffaa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2c1f3a6ad3ffaa2)]
    fn rust_d2c1f3a6ad3ffaa2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2c1f3a6ad3ffaa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c1f3a6ad3ffaa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C1F3A6AD3FFAA2,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_d2c1f3a6ad3ffaa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c1f3a6ad3ffaa2)]
    fn reference_d2c1f3a6ad3ffaa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c1f3a6ad3ffaa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d54b58c2f3786043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D54B58C2F3786043,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d54b58c2f3786043"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d54b58c2f3786043)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d54b58c2f3786043)]
    fn rust_d54b58c2f3786043(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d54b58c2f3786043"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d54b58c2f3786043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D54B58C2F3786043,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d54b58c2f3786043"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d54b58c2f3786043)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d54b58c2f3786043)]
    fn reference_d54b58c2f3786043(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d54b58c2f3786043"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da8c997ce6c91cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA8C997CE6C91CDC,
        GROUP_NAME,
        "count_rust_0_9a_z_da8c997ce6c91cdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da8c997ce6c91cdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da8c997ce6c91cdc)]
    fn rust_da8c997ce6c91cdc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da8c997ce6c91cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da8c997ce6c91cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA8C997CE6C91CDC,
        GROUP_NAME,
        "count_rust_0_9a_z_da8c997ce6c91cdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da8c997ce6c91cdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da8c997ce6c91cdc)]
    fn reference_da8c997ce6c91cdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da8c997ce6c91cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0718bdeb4d675ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0718BDEB4D675EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0718bdeb4d675ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0718bdeb4d675ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0718bdeb4d675ea)]
    fn rust_f0718bdeb4d675ea(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0718bdeb4d675ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0718bdeb4d675ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0718BDEB4D675EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0718bdeb4d675ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0718bdeb4d675ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0718bdeb4d675ea)]
    fn reference_f0718bdeb4d675ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0718bdeb4d675ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7240f27162e814a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7240F27162E814A5,
        GROUP_NAME,
        "count_rust_a_za_z_0_7240f27162e814a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7240f27162e814a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7240f27162e814a5)]
    fn rust_7240f27162e814a5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7240f27162e814a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7240f27162e814a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7240F27162E814A5,
        GROUP_NAME,
        "count_rust_a_za_z_0_7240f27162e814a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7240f27162e814a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7240f27162e814a5)]
    fn reference_7240f27162e814a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7240f27162e814a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_add1012138dca413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADD1012138DCA413,
        GROUP_NAME,
        "count_rust_a_z_a_z_add1012138dca413"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_add1012138dca413)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_add1012138dca413)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_add1012138dca413)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_add1012138dca413)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_add1012138dca413)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_add1012138dca413)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_add1012138dca413)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_add1012138dca413)]
    #[bench::space_run(args = (8usize), setup = setup_rust_add1012138dca413)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_add1012138dca413)]
    #[bench::alternating(args = (10usize), setup = setup_rust_add1012138dca413)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_add1012138dca413)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_add1012138dca413)]
    fn rust_add1012138dca413(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_add1012138dca413"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_add1012138dca413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADD1012138DCA413,
        GROUP_NAME,
        "count_rust_a_z_a_z_add1012138dca413"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_add1012138dca413)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_add1012138dca413)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_add1012138dca413)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_add1012138dca413)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_add1012138dca413)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_add1012138dca413)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_add1012138dca413)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_add1012138dca413)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_add1012138dca413)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_add1012138dca413)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_add1012138dca413)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_add1012138dca413)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_add1012138dca413)]
    fn reference_add1012138dca413(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_add1012138dca413"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee0efc125d61413c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE0EFC125D61413C, GROUP_NAME, "count_rust_0_9_ee0efc125d61413c")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee0efc125d61413c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee0efc125d61413c)]
    fn rust_ee0efc125d61413c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee0efc125d61413c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee0efc125d61413c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE0EFC125D61413C,
        GROUP_NAME,
        "count_rust_0_9_ee0efc125d61413c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee0efc125d61413c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee0efc125d61413c)]
    fn reference_ee0efc125d61413c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee0efc125d61413c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b9b59418dc98a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B9B59418DC98A2B,
        GROUP_NAME,
        "count_rust_a_z0_9_zip_1b9b59418dc98a2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b9b59418dc98a2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b9b59418dc98a2b)]
    fn rust_1b9b59418dc98a2b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b9b59418dc98a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b9b59418dc98a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B9B59418DC98A2B,
        GROUP_NAME,
        "count_rust_a_z0_9_zip_1b9b59418dc98a2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b9b59418dc98a2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b9b59418dc98a2b)]
    fn reference_1b9b59418dc98a2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b9b59418dc98a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ced493179deabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6CED493179DEABB, GROUP_NAME, "count_rust_a_z_f6ced493179deabb")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ced493179deabb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ced493179deabb)]
    fn rust_f6ced493179deabb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ced493179deabb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ced493179deabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6CED493179DEABB,
        GROUP_NAME,
        "count_rust_a_z_f6ced493179deabb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ced493179deabb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ced493179deabb)]
    fn reference_f6ced493179deabb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ced493179deabb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c47abc505af0642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C47ABC505AF0642,
        GROUP_NAME,
        "count_rust_0_9a_z_0_5c47abc505af0642"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c47abc505af0642)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c47abc505af0642)]
    fn rust_5c47abc505af0642(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c47abc505af0642"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c47abc505af0642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C47ABC505AF0642,
        GROUP_NAME,
        "count_rust_0_9a_z_0_5c47abc505af0642"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c47abc505af0642)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c47abc505af0642)]
    fn reference_5c47abc505af0642(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c47abc505af0642"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_665e9176e28156cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_665E9176E28156CC,
        GROUP_NAME,
        "count_rust_a_za_z_665e9176e28156cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_665e9176e28156cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_665e9176e28156cc)]
    fn rust_665e9176e28156cc(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_665e9176e28156cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_665e9176e28156cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_665E9176E28156CC,
        GROUP_NAME,
        "count_rust_a_za_z_665e9176e28156cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_665e9176e28156cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_665e9176e28156cc)]
    fn reference_665e9176e28156cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_665e9176e28156cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85875ab7fa4c5176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85875AB7FA4C5176,
        GROUP_NAME,
        "count_rust_0_9_0_9_85875ab7fa4c5176"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85875ab7fa4c5176)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85875ab7fa4c5176)]
    fn rust_85875ab7fa4c5176(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85875ab7fa4c5176"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85875ab7fa4c5176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85875AB7FA4C5176,
        GROUP_NAME,
        "count_rust_0_9_0_9_85875ab7fa4c5176"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85875ab7fa4c5176)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85875ab7fa4c5176)]
    fn reference_85875ab7fa4c5176(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85875ab7fa4c5176"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df030c5931eac19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF030C5931EAC19D,
        GROUP_NAME,
        "count_rust_0_9_0_9_df030c5931eac19d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df030c5931eac19d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df030c5931eac19d)]
    fn rust_df030c5931eac19d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df030c5931eac19d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df030c5931eac19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF030C5931EAC19D,
        GROUP_NAME,
        "count_rust_0_9_0_9_df030c5931eac19d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df030c5931eac19d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df030c5931eac19d)]
    fn reference_df030c5931eac19d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df030c5931eac19d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8f9eca68003ec9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8F9ECA68003EC9C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8f9eca68003ec9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8f9eca68003ec9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8f9eca68003ec9c)]
    fn rust_c8f9eca68003ec9c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8f9eca68003ec9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8f9eca68003ec9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8F9ECA68003EC9C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8f9eca68003ec9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8f9eca68003ec9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8f9eca68003ec9c)]
    fn reference_c8f9eca68003ec9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8f9eca68003ec9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_139c146df707d734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_139C146DF707D734,
        GROUP_NAME,
        "count_rust_a_za_z0_9_139c146df707d734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_139c146df707d734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_139c146df707d734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_139c146df707d734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_139c146df707d734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_139c146df707d734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_139c146df707d734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_139c146df707d734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_139c146df707d734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_139c146df707d734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_139c146df707d734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_139c146df707d734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_139c146df707d734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_139c146df707d734)]
    fn rust_139c146df707d734(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_139c146df707d734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_139c146df707d734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_139C146DF707D734,
        GROUP_NAME,
        "count_rust_a_za_z0_9_139c146df707d734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_139c146df707d734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_139c146df707d734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_139c146df707d734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_139c146df707d734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_139c146df707d734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_139c146df707d734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_139c146df707d734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_139c146df707d734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_139c146df707d734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_139c146df707d734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_139c146df707d734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_139c146df707d734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_139c146df707d734)]
    fn reference_139c146df707d734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_139c146df707d734"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17d8bfb0c3d600b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17D8BFB0C3D600B8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_17d8bfb0c3d600b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17d8bfb0c3d600b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17d8bfb0c3d600b8)]
    fn rust_17d8bfb0c3d600b8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17d8bfb0c3d600b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17d8bfb0c3d600b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17D8BFB0C3D600B8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_17d8bfb0c3d600b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17d8bfb0c3d600b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17d8bfb0c3d600b8)]
    fn reference_17d8bfb0c3d600b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17d8bfb0c3d600b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22d866979cd4e6b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22D866979CD4E6B5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_22d866979cd4e6b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22d866979cd4e6b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22d866979cd4e6b5)]
    fn rust_22d866979cd4e6b5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22d866979cd4e6b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22d866979cd4e6b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22D866979CD4E6B5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_22d866979cd4e6b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22d866979cd4e6b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22d866979cd4e6b5)]
    fn reference_22d866979cd4e6b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22d866979cd4e6b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24de920ab6b901f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24DE920AB6B901F6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_24de920ab6b901f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24de920ab6b901f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24de920ab6b901f6)]
    fn rust_24de920ab6b901f6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24de920ab6b901f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24de920ab6b901f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24DE920AB6B901F6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_24de920ab6b901f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24de920ab6b901f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24de920ab6b901f6)]
    fn reference_24de920ab6b901f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24de920ab6b901f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bc710f8a94cd369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BC710F8A94CD369,
        GROUP_NAME,
        "count_rust_0_9a_f_4_2bc710f8a94cd369"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bc710f8a94cd369)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bc710f8a94cd369)]
    fn rust_2bc710f8a94cd369(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bc710f8a94cd369"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bc710f8a94cd369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BC710F8A94CD369,
        GROUP_NAME,
        "count_rust_0_9a_f_4_2bc710f8a94cd369"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bc710f8a94cd369)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bc710f8a94cd369)]
    fn reference_2bc710f8a94cd369(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bc710f8a94cd369"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_339d6717436c87f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_339D6717436C87F0,
        GROUP_NAME,
        "count_rust_0_9a_f_5_339d6717436c87f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_339d6717436c87f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_339d6717436c87f0)]
    fn rust_339d6717436c87f0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_339d6717436c87f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_339d6717436c87f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_339D6717436C87F0,
        GROUP_NAME,
        "count_rust_0_9a_f_5_339d6717436c87f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_339d6717436c87f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_339d6717436c87f0)]
    fn reference_339d6717436c87f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_339d6717436c87f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37bcc0ec0c4b900e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37BCC0EC0C4B900E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_37bcc0ec0c4b900e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37bcc0ec0c4b900e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37bcc0ec0c4b900e)]
    fn rust_37bcc0ec0c4b900e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37bcc0ec0c4b900e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37bcc0ec0c4b900e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37BCC0EC0C4B900E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_37bcc0ec0c4b900e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37bcc0ec0c4b900e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37bcc0ec0c4b900e)]
    fn reference_37bcc0ec0c4b900e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37bcc0ec0c4b900e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40a0d46b5edba324(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40A0D46B5EDBA324,
        GROUP_NAME,
        "count_rust_0_9a_f_32_40a0d46b5edba324"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40a0d46b5edba324)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40a0d46b5edba324)]
    fn rust_40a0d46b5edba324(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40a0d46b5edba324"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40a0d46b5edba324(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40A0D46B5EDBA324,
        GROUP_NAME,
        "count_rust_0_9a_f_32_40a0d46b5edba324"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40a0d46b5edba324)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40a0d46b5edba324)]
    fn reference_40a0d46b5edba324(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40a0d46b5edba324"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d54d1ce5ddc224e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D54D1CE5DDC224E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5d54d1ce5ddc224e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d54d1ce5ddc224e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d54d1ce5ddc224e)]
    fn rust_5d54d1ce5ddc224e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d54d1ce5ddc224e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d54d1ce5ddc224e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D54D1CE5DDC224E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5d54d1ce5ddc224e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d54d1ce5ddc224e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d54d1ce5ddc224e)]
    fn reference_5d54d1ce5ddc224e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d54d1ce5ddc224e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6304b046e9c19b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6304B046E9C19B17,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6304b046e9c19b17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6304b046e9c19b17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6304b046e9c19b17)]
    fn rust_6304b046e9c19b17(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6304b046e9c19b17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6304b046e9c19b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6304B046E9C19B17,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6304b046e9c19b17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6304b046e9c19b17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6304b046e9c19b17)]
    fn reference_6304b046e9c19b17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6304b046e9c19b17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_644f1be9593569b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_644F1BE9593569B5,
        GROUP_NAME,
        "count_rust_a_a_f0_9_644f1be9593569b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_644f1be9593569b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_644f1be9593569b5)]
    fn rust_644f1be9593569b5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_644f1be9593569b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_644f1be9593569b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_644F1BE9593569B5,
        GROUP_NAME,
        "count_rust_a_a_f0_9_644f1be9593569b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_644f1be9593569b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_644f1be9593569b5)]
    fn reference_644f1be9593569b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_644f1be9593569b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e49fc60a0e120a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E49FC60A0E120A6,
        GROUP_NAME,
        "count_rust_a_f0_9_12_6e49fc60a0e120a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e49fc60a0e120a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e49fc60a0e120a6)]
    fn rust_6e49fc60a0e120a6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e49fc60a0e120a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e49fc60a0e120a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E49FC60A0E120A6,
        GROUP_NAME,
        "count_rust_a_f0_9_12_6e49fc60a0e120a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e49fc60a0e120a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e49fc60a0e120a6)]
    fn reference_6e49fc60a0e120a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e49fc60a0e120a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_715b8f8e83b1060d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_715B8F8E83B1060D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_715b8f8e83b1060d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_715b8f8e83b1060d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_715b8f8e83b1060d)]
    fn rust_715b8f8e83b1060d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_715b8f8e83b1060d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_715b8f8e83b1060d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_715B8F8E83B1060D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_715b8f8e83b1060d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_715b8f8e83b1060d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_715b8f8e83b1060d)]
    fn reference_715b8f8e83b1060d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_715b8f8e83b1060d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71a6d50a7a8eefaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71A6D50A7A8EEFAF,
        GROUP_NAME,
        "count_rust_0_9a_f_4_71a6d50a7a8eefaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71a6d50a7a8eefaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71a6d50a7a8eefaf)]
    fn rust_71a6d50a7a8eefaf(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71a6d50a7a8eefaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71a6d50a7a8eefaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71A6D50A7A8EEFAF,
        GROUP_NAME,
        "count_rust_0_9a_f_4_71a6d50a7a8eefaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71a6d50a7a8eefaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71a6d50a7a8eefaf)]
    fn reference_71a6d50a7a8eefaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71a6d50a7a8eefaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71dc34320b76890f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71DC34320B76890F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_71dc34320b76890f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71dc34320b76890f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71dc34320b76890f)]
    fn rust_71dc34320b76890f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71dc34320b76890f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71dc34320b76890f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71DC34320B76890F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_71dc34320b76890f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71dc34320b76890f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71dc34320b76890f)]
    fn reference_71dc34320b76890f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71dc34320b76890f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8243605d2fd120e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8243605D2FD120E1,
        GROUP_NAME,
        "count_rust_0_9_4_8_8243605d2fd120e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8243605d2fd120e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8243605d2fd120e1)]
    fn rust_8243605d2fd120e1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8243605d2fd120e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8243605d2fd120e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8243605D2FD120E1,
        GROUP_NAME,
        "count_rust_0_9_4_8_8243605d2fd120e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8243605d2fd120e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8243605d2fd120e1)]
    fn reference_8243605d2fd120e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8243605d2fd120e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94582778ec1b8848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_94582778EC1B8848, GROUP_NAME, "count_rust_0_9_3_94582778ec1b8848")]
    #[bench::empty(args = (0usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94582778ec1b8848)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94582778ec1b8848)]
    fn rust_94582778ec1b8848(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94582778ec1b8848"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94582778ec1b8848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94582778EC1B8848,
        GROUP_NAME,
        "count_rust_0_9_3_94582778ec1b8848"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94582778ec1b8848)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94582778ec1b8848)]
    fn reference_94582778ec1b8848(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94582778ec1b8848"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94df5b97bb3de3c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94DF5B97BB3DE3C0,
        GROUP_NAME,
        "count_rust_0_9_7_15_94df5b97bb3de3c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94df5b97bb3de3c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94df5b97bb3de3c0)]
    fn rust_94df5b97bb3de3c0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94df5b97bb3de3c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94df5b97bb3de3c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94DF5B97BB3DE3C0,
        GROUP_NAME,
        "count_rust_0_9_7_15_94df5b97bb3de3c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94df5b97bb3de3c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94df5b97bb3de3c0)]
    fn reference_94df5b97bb3de3c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94df5b97bb3de3c0"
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
                criterion::BenchmarkId::new(RUST_D2C1F3A6AD3FFAA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2c1f3a6ad3ffaa2(regime);
                    bencher.iter(|| rust_d2c1f3a6ad3ffaa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C1F3A6AD3FFAA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c1f3a6ad3ffaa2(regime);
                    bencher.iter(|| reference_d2c1f3a6ad3ffaa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D54B58C2F3786043.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d54b58c2f3786043(regime);
                    bencher.iter(|| rust_d54b58c2f3786043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D54B58C2F3786043.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d54b58c2f3786043(regime);
                    bencher.iter(|| reference_d54b58c2f3786043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA8C997CE6C91CDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da8c997ce6c91cdc(regime);
                    bencher.iter(|| rust_da8c997ce6c91cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA8C997CE6C91CDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da8c997ce6c91cdc(regime);
                    bencher.iter(|| reference_da8c997ce6c91cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0718BDEB4D675EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0718bdeb4d675ea(regime);
                    bencher.iter(|| rust_f0718bdeb4d675ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0718BDEB4D675EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0718bdeb4d675ea(regime);
                    bencher.iter(|| reference_f0718bdeb4d675ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7240F27162E814A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7240f27162e814a5(regime);
                    bencher.iter(|| rust_7240f27162e814a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7240F27162E814A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7240f27162e814a5(regime);
                    bencher.iter(|| reference_7240f27162e814a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADD1012138DCA413.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_add1012138dca413(regime);
                    bencher.iter(|| rust_add1012138dca413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADD1012138DCA413.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_add1012138dca413(regime);
                    bencher.iter(|| reference_add1012138dca413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE0EFC125D61413C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee0efc125d61413c(regime);
                    bencher.iter(|| rust_ee0efc125d61413c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE0EFC125D61413C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee0efc125d61413c(regime);
                    bencher.iter(|| reference_ee0efc125d61413c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B9B59418DC98A2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b9b59418dc98a2b(regime);
                    bencher.iter(|| rust_1b9b59418dc98a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B9B59418DC98A2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b9b59418dc98a2b(regime);
                    bencher.iter(|| reference_1b9b59418dc98a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6CED493179DEABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ced493179deabb(regime);
                    bencher.iter(|| rust_f6ced493179deabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6CED493179DEABB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ced493179deabb(regime);
                    bencher.iter(|| reference_f6ced493179deabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C47ABC505AF0642.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c47abc505af0642(regime);
                    bencher.iter(|| rust_5c47abc505af0642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C47ABC505AF0642.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c47abc505af0642(regime);
                    bencher.iter(|| reference_5c47abc505af0642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_665E9176E28156CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_665e9176e28156cc(regime);
                    bencher.iter(|| rust_665e9176e28156cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_665E9176E28156CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_665e9176e28156cc(regime);
                    bencher.iter(|| reference_665e9176e28156cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85875AB7FA4C5176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85875ab7fa4c5176(regime);
                    bencher.iter(|| rust_85875ab7fa4c5176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85875AB7FA4C5176.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85875ab7fa4c5176(regime);
                    bencher.iter(|| reference_85875ab7fa4c5176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF030C5931EAC19D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df030c5931eac19d(regime);
                    bencher.iter(|| rust_df030c5931eac19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF030C5931EAC19D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df030c5931eac19d(regime);
                    bencher.iter(|| reference_df030c5931eac19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8F9ECA68003EC9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8f9eca68003ec9c(regime);
                    bencher.iter(|| rust_c8f9eca68003ec9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8F9ECA68003EC9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8f9eca68003ec9c(regime);
                    bencher.iter(|| reference_c8f9eca68003ec9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_139C146DF707D734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_139c146df707d734(regime);
                    bencher.iter(|| rust_139c146df707d734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_139C146DF707D734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_139c146df707d734(regime);
                    bencher.iter(|| reference_139c146df707d734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17D8BFB0C3D600B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17d8bfb0c3d600b8(regime);
                    bencher.iter(|| rust_17d8bfb0c3d600b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17D8BFB0C3D600B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17d8bfb0c3d600b8(regime);
                    bencher.iter(|| reference_17d8bfb0c3d600b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22D866979CD4E6B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22d866979cd4e6b5(regime);
                    bencher.iter(|| rust_22d866979cd4e6b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22D866979CD4E6B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22d866979cd4e6b5(regime);
                    bencher.iter(|| reference_22d866979cd4e6b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24DE920AB6B901F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24de920ab6b901f6(regime);
                    bencher.iter(|| rust_24de920ab6b901f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24DE920AB6B901F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24de920ab6b901f6(regime);
                    bencher.iter(|| reference_24de920ab6b901f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BC710F8A94CD369.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bc710f8a94cd369(regime);
                    bencher.iter(|| rust_2bc710f8a94cd369(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BC710F8A94CD369.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bc710f8a94cd369(regime);
                    bencher.iter(|| reference_2bc710f8a94cd369(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_339D6717436C87F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_339d6717436c87f0(regime);
                    bencher.iter(|| rust_339d6717436c87f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_339D6717436C87F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_339d6717436c87f0(regime);
                    bencher.iter(|| reference_339d6717436c87f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37BCC0EC0C4B900E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37bcc0ec0c4b900e(regime);
                    bencher.iter(|| rust_37bcc0ec0c4b900e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37BCC0EC0C4B900E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37bcc0ec0c4b900e(regime);
                    bencher.iter(|| reference_37bcc0ec0c4b900e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40A0D46B5EDBA324.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40a0d46b5edba324(regime);
                    bencher.iter(|| rust_40a0d46b5edba324(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40A0D46B5EDBA324.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40a0d46b5edba324(regime);
                    bencher.iter(|| reference_40a0d46b5edba324(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D54D1CE5DDC224E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d54d1ce5ddc224e(regime);
                    bencher.iter(|| rust_5d54d1ce5ddc224e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D54D1CE5DDC224E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d54d1ce5ddc224e(regime);
                    bencher.iter(|| reference_5d54d1ce5ddc224e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6304B046E9C19B17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6304b046e9c19b17(regime);
                    bencher.iter(|| rust_6304b046e9c19b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6304B046E9C19B17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6304b046e9c19b17(regime);
                    bencher.iter(|| reference_6304b046e9c19b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_644F1BE9593569B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_644f1be9593569b5(regime);
                    bencher.iter(|| rust_644f1be9593569b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_644F1BE9593569B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_644f1be9593569b5(regime);
                    bencher.iter(|| reference_644f1be9593569b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E49FC60A0E120A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e49fc60a0e120a6(regime);
                    bencher.iter(|| rust_6e49fc60a0e120a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E49FC60A0E120A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e49fc60a0e120a6(regime);
                    bencher.iter(|| reference_6e49fc60a0e120a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_715B8F8E83B1060D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_715b8f8e83b1060d(regime);
                    bencher.iter(|| rust_715b8f8e83b1060d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_715B8F8E83B1060D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_715b8f8e83b1060d(regime);
                    bencher.iter(|| reference_715b8f8e83b1060d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71A6D50A7A8EEFAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71a6d50a7a8eefaf(regime);
                    bencher.iter(|| rust_71a6d50a7a8eefaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71A6D50A7A8EEFAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71a6d50a7a8eefaf(regime);
                    bencher.iter(|| reference_71a6d50a7a8eefaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71DC34320B76890F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71dc34320b76890f(regime);
                    bencher.iter(|| rust_71dc34320b76890f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71DC34320B76890F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71dc34320b76890f(regime);
                    bencher.iter(|| reference_71dc34320b76890f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8243605D2FD120E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8243605d2fd120e1(regime);
                    bencher.iter(|| rust_8243605d2fd120e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8243605D2FD120E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8243605d2fd120e1(regime);
                    bencher.iter(|| reference_8243605d2fd120e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94582778EC1B8848.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94582778ec1b8848(regime);
                    bencher.iter(|| rust_94582778ec1b8848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94582778EC1B8848.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94582778ec1b8848(regime);
                    bencher.iter(|| reference_94582778ec1b8848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94DF5B97BB3DE3C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94df5b97bb3de3c0(regime);
                    bencher.iter(|| rust_94df5b97bb3de3c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94DF5B97BB3DE3C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94df5b97bb3de3c0(regime);
                    bencher.iter(|| reference_94df5b97bb3de3c0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D2C1F3A6AD3FFAA2 , REFERENCE_D2C1F3A6AD3FFAA2 , RUST_D54B58C2F3786043 , REFERENCE_D54B58C2F3786043 , RUST_DA8C997CE6C91CDC , REFERENCE_DA8C997CE6C91CDC , RUST_F0718BDEB4D675EA , REFERENCE_F0718BDEB4D675EA , RUST_7240F27162E814A5 , REFERENCE_7240F27162E814A5 , RUST_ADD1012138DCA413 , REFERENCE_ADD1012138DCA413 , RUST_EE0EFC125D61413C , REFERENCE_EE0EFC125D61413C , RUST_1B9B59418DC98A2B , REFERENCE_1B9B59418DC98A2B , RUST_F6CED493179DEABB , REFERENCE_F6CED493179DEABB , RUST_5C47ABC505AF0642 , REFERENCE_5C47ABC505AF0642 , RUST_665E9176E28156CC , REFERENCE_665E9176E28156CC , RUST_85875AB7FA4C5176 , REFERENCE_85875AB7FA4C5176 , RUST_DF030C5931EAC19D , REFERENCE_DF030C5931EAC19D , RUST_C8F9ECA68003EC9C , REFERENCE_C8F9ECA68003EC9C , RUST_139C146DF707D734 , REFERENCE_139C146DF707D734 , RUST_17D8BFB0C3D600B8 , REFERENCE_17D8BFB0C3D600B8 , RUST_22D866979CD4E6B5 , REFERENCE_22D866979CD4E6B5 , RUST_24DE920AB6B901F6 , REFERENCE_24DE920AB6B901F6 , RUST_2BC710F8A94CD369 , REFERENCE_2BC710F8A94CD369 , RUST_339D6717436C87F0 , REFERENCE_339D6717436C87F0 , RUST_37BCC0EC0C4B900E , REFERENCE_37BCC0EC0C4B900E , RUST_40A0D46B5EDBA324 , REFERENCE_40A0D46B5EDBA324 , RUST_5D54D1CE5DDC224E , REFERENCE_5D54D1CE5DDC224E , RUST_6304B046E9C19B17 , REFERENCE_6304B046E9C19B17 , RUST_644F1BE9593569B5 , REFERENCE_644F1BE9593569B5 , RUST_6E49FC60A0E120A6 , REFERENCE_6E49FC60A0E120A6 , RUST_715B8F8E83B1060D , REFERENCE_715B8F8E83B1060D , RUST_71A6D50A7A8EEFAF , REFERENCE_71A6D50A7A8EEFAF , RUST_71DC34320B76890F , REFERENCE_71DC34320B76890F , RUST_8243605D2FD120E1 , REFERENCE_8243605D2FD120E1 , RUST_94582778EC1B8848 , REFERENCE_94582778EC1B8848 , RUST_94DF5B97BB3DE3C0 , REFERENCE_94DF5B97BB3DE3C0] , } , } ,);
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
