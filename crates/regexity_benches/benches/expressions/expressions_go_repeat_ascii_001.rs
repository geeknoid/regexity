//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_001";
regexity::regex!(Native0, "\\?pwd=([0-9a-zA-Z]+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\?pwd=([0-9a-zA-Z]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "total entries: ([0-9]+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "total entries: ([0-9]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "image-registry\\.openshift-image-registry\\.svc:5000\\/openshift\\/([A-Za-z0-9._-]+)[@:A-Za-z0-9._-]*",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "image-registry\\.openshift-image-registry\\.svc:5000\\/openshift\\/([A-Za-z0-9._-]+)[@:A-Za-z0-9._-]*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\$\\{steps\\.([a-zA-Z0-9_-]+)\\.([a-zA-Z0-9_]+)\\}",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\$\\{steps\\.([a-zA-Z0-9_-]+)\\.([a-zA-Z0-9_]+)\\}",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{([A-Za-z0-9_-]{55,})\\}", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{([A-Za-z0-9_-]{55,})\\}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Please retry in ([0-9.]+)s", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Please retry in ([0-9.]+)s", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\{\\{secret:([A-Za-z0-9_.-]+)\\}\\}",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\{\\{secret:([A-Za-z0-9_.-]+)\\}\\}",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\[([a-zA-Z@\",-_]+)\\]", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\[([a-zA-Z@\",-_]+)\\]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "/part\\.([0-9]+)/", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "/part\\.([0-9]+)/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "/\\*([A-Z_]+)\\*/", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "/\\*([A-Z_]+)\\*/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\$\\{([a-zA-Z0-9_]+)\\}", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\$\\{([a-zA-Z0-9_]+)\\}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\[([a-zA-Z@\",-]+)\\]", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\[([a-zA-Z@\",-]+)\\]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "__\\$([a-f0-9]+)\\$__", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "__\\$([a-f0-9]+)\\$__", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\\\u([0-9a-zA-Z]{4})", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\\\u([0-9a-zA-Z]{4})", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\"videoId\":\"([a-zA-Z0-9_-]{11})\"",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\"videoId\":\"([a-zA-Z0-9_-]{11})\"",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\x1b\\[([0-9;]*)m", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\x1b\\[([0-9;]*)m", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "_0[xX](([0-9a-fA-F][0-9a-fA-F])+)_", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "_0[xX](([0-9a-fA-F][0-9a-fA-F])+)_", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\{[a-zA-Z_][a-zA-Z0-9_]*\\}", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\{[a-zA-Z_][a-zA-Z0-9_]*\\}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "github_pat_[A-Za-z0-9_]{50,}", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "github_pat_[A-Za-z0-9_]{50,}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "sk-[A-Za-z0-9_-]{12,}", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "sk-[A-Za-z0-9_-]{12,}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "ghp_[A-Za-z0-9]{30,}", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "ghp_[A-Za-z0-9]{30,}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.[0-9]{4,}", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.[0-9]{4,}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "kandev_pat_[A-Za-z0-9_]+", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "kandev_pat_[A-Za-z0-9_]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "https://p\\.scdn\\.co/mp3-preview/[a-zA-Z0-9]+",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "https://p\\.scdn\\.co/mp3-preview/[a-zA-Z0-9]+",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "0x[0-9a-fA-F]+", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "0x[0-9a-fA-F]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\$[0-9]+", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\$[0-9]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\[[0-9]+[smhdwy]", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\[[0-9]+[smhdwy]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "Speed: [0-9]+[a-zA-Z]+/s", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "Speed: [0-9]+[a-zA-Z]+/s", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\{[a-zA-Z0-9_-]+}", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\{[a-zA-Z0-9_-]+}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "<P[A-Za-z1-9]+>", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<P[A-Za-z1-9]+>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\[[-:0-9]+\\]", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\[[-:0-9]+\\]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "__[A-Z0-9_]+__", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "__[A-Z0-9_]+__", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16398usize,
        id: "d984fc4708e2bc96",
        pattern: "\\?pwd=([0-9a-zA-Z]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L28",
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
        index: 13820usize,
        id: "de12630dcb34b037",
        pattern: "total entries: ([0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/dbce273b35867b1559301d5b72dc1d557264ec1b/daemon/libnetwork/cmd/networkdb-test/dbclient/ndbClient.go",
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
        index: 16062usize,
        id: "4fb33e62373fbc2b",
        pattern: "image-registry\\.openshift-image-registry\\.svc:5000\\/openshift\\/([A-Za-z0-9._-]+)[@:A-Za-z0-9._-]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/test/extended/util/image/image.go#L32",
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
        index: 15897usize,
        id: "2634867a4b390853",
        pattern: "\\$\\{steps\\.([a-zA-Z0-9_-]+)\\.([a-zA-Z0-9_]+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rorkai/App-Store-Connect-CLI/blob/5dc8846bfd709a604808610a8a617ee5b19ea2bc/internal/workflow/interpolate.go#L15",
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
        index: 8463usize,
        id: "0652b890f749351c",
        pattern: "\\{([A-Za-z0-9_-]{55,})\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/googlephotos/googlephotos.go",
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
        index: 15947usize,
        id: "494052caab917845",
        pattern: "Please retry in ([0-9.]+)s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/BingChanCN/BC2api/blob/6247c3c4add3697d0efc779829e34aedbac66962/backend/internal/service/gemini_messages_compat_service.go#L1749",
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
        index: 16335usize,
        id: "54ebe98ebf635321",
        pattern: "\\{\\{secret:([A-Za-z0-9_.-]+)\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/benjaminLedel/covey/blob/383751de572fd93c9dbd1aa24e9ec42d1c32704f/internal/daemon/actionproxy.go#L452",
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
        index: 7363usize,
        id: "5949c116ab40217f",
        pattern: "\\[([a-zA-Z@\",-_]+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/weblatedl.go",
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
        index: 3642usize,
        id: "7453314886041ace",
        pattern: "/part\\.([0-9]+)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/docs/debugging/xl-meta/main.go",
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
        index: 15999usize,
        id: "7674838aa9b32446",
        pattern: "/\\*([A-Z_]+)\\*/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trpc-group/trpc-agent-go/blob/91bde85eb243333b2b33fe89061f2218ede00c99/examples/agui/server/react/main.go#L202",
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
        index: 16095usize,
        id: "9fc41e18728e3b32",
        pattern: "\\$\\{([a-zA-Z0-9_]+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubermatic/kubermatic/blob/40366168802bd75b968020f8edefa58804e28b4f/pkg/resources/data.go#L66",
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
        index: 7362usize,
        id: "d8f69bd7ae1fe330",
        pattern: "\\[([a-zA-Z@\",-]+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/transifexdl.go",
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
        index: 13014usize,
        id: "ff6edce3015a792d",
        pattern: "__\\$([a-f0-9]+)\\$__",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/abi/abigen/bindv2.go",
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
        index: 15992usize,
        id: "a6ccf6864e7cfc65",
        pattern: "\\\\u([0-9a-zA-Z]{4})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Snehal1112/task-manage/blob/78954172951733ff92b0ec643a112273924456bc/pkg/mod/golang.org/x/text@v0.14.0/internal/export/idna/idna_test.go#L104",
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
        index: 16570usize,
        id: "5d972bdc09517b6c",
        pattern: "\"videoId\":\"([a-zA-Z0-9_-]{11})\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Danztee/shazam-build/blob/d5069d61a6ac84b1718cbbdb770726b1db1f5795/internal/download/service.go#L50",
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
        index: 16718usize,
        id: "80731170ade175d4",
        pattern: "\\x1b\\[([0-9;]*)m",
        engine: "Go regexp (RE2)",
        url: "https://github.com/praxis-labs-io/zen-octo/blob/0976dfcea000623d1af0a8876898588ac1d8a4b6/internal/tui/prview/merge_test.go#L652",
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
        index: 12986usize,
        id: "3e970fd9b084e70e",
        pattern: "_0[xX](([0-9a-fA-F][0-9a-fA-F])+)_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/setting/config_env.go",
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
        index: 16035usize,
        id: "736823740031beb5",
        pattern: "\\{[a-zA-Z_][a-zA-Z0-9_]*\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Servosity/msp-skills/blob/0fd316826d9993758a1c75863e03223c38bf1edb/skills/xero/cli/internal/cli/sync.go#L33",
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
        index: 16104usize,
        id: "292812e74c85d10f",
        pattern: "github_pat_[A-Za-z0-9_]{50,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L25",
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
        index: 16103usize,
        id: "437f3581b76e6a87",
        pattern: "sk-[A-Za-z0-9_-]{12,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L24",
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
        index: 16105usize,
        id: "478535d76d941d96",
        pattern: "ghp_[A-Za-z0-9]{30,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L26",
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
        index: 6674usize,
        id: "4d184bc85882cc71",
        pattern: "\\.[0-9]{4,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/common/format.go",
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
        index: 16106usize,
        id: "522356ec0dee5017",
        pattern: "kandev_pat_[A-Za-z0-9_]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L30",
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
        index: 16060usize,
        id: "95a2be322779aa50",
        pattern: "https://p\\.scdn\\.co/mp3-preview/[a-zA-Z0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Ace7753/vibeandroid/blob/514913ebf44bf527629ccf88edc19f8152511daa/engines/merger/backend/spotify_metadata.go#L1824",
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
        index: 3690usize,
        id: "a5dd030564a2fa84",
        pattern: "0x[0-9a-fA-F]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_pmt/intel_pmt.go",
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
        index: 6273usize,
        id: "a99613b0c86bedac",
        pattern: "\\$[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/middlewares/ingressnginx/rewritetarget/rewrite_target.go",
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
        index: 16571usize,
        id: "503fa83e88baa281",
        pattern: "\\[[0-9]+[smhdwy]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cuihairu/croupier/blob/bb32c8dac1dd117764f390e046a2fdb5997af3b3/internal/platform/lbstats/lbstats.go#L90",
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
        index: 5170usize,
        id: "34cdfff874dcc54a",
        pattern: "Speed: [0-9]+[a-zA-Z]+/s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/network_linux.go",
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
        index: 8494usize,
        id: "33085ff79a06dc30",
        pattern: "\\{[a-zA-Z0-9_-]+}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/prometheusx/metrics.go",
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
        index: 15727usize,
        id: "a846f99524c212af",
        pattern: "<P[A-Za-z1-9]+>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/sve/instruction.go#L57",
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
        index: 7400usize,
        id: "baae5cbd3350815f",
        pattern: "\\[[-:0-9]+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 16139usize,
        id: "e03923bf1ff8e5cd",
        pattern: "__[A-Z0-9_]+__",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sowens81/platform-orchestrator/blob/c68e5d66523796805cd82206531c7349cd878c35/internal/template/render.go#L9",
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
    fn setup_rust_d984fc4708e2bc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D984FC4708E2BC96,
        GROUP_NAME,
        "count_rust_pwd_0_9a_za_d984fc4708e2bc96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d984fc4708e2bc96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d984fc4708e2bc96)]
    fn rust_d984fc4708e2bc96(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d984fc4708e2bc96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d984fc4708e2bc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D984FC4708E2BC96,
        GROUP_NAME,
        "count_rust_pwd_0_9a_za_d984fc4708e2bc96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d984fc4708e2bc96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d984fc4708e2bc96)]
    fn reference_d984fc4708e2bc96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d984fc4708e2bc96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de12630dcb34b037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE12630DCB34B037,
        GROUP_NAME,
        "count_rust_total_entries_0_9_de12630dcb34b037"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de12630dcb34b037)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de12630dcb34b037)]
    fn rust_de12630dcb34b037(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de12630dcb34b037"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de12630dcb34b037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE12630DCB34B037,
        GROUP_NAME,
        "count_rust_total_entries_0_9_de12630dcb34b037"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de12630dcb34b037)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de12630dcb34b037)]
    fn reference_de12630dcb34b037(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de12630dcb34b037"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fb33e62373fbc2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FB33E62373FBC2B,
        GROUP_NAME,
        "count_rust_image_registry_openshift_ima_4fb33e62373fbc2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fb33e62373fbc2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fb33e62373fbc2b)]
    fn rust_4fb33e62373fbc2b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fb33e62373fbc2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fb33e62373fbc2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FB33E62373FBC2B,
        GROUP_NAME,
        "count_rust_image_registry_openshift_ima_4fb33e62373fbc2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fb33e62373fbc2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fb33e62373fbc2b)]
    fn reference_4fb33e62373fbc2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fb33e62373fbc2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2634867a4b390853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2634867A4B390853,
        GROUP_NAME,
        "count_rust_steps_a_za_z0_2634867a4b390853"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2634867a4b390853)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2634867a4b390853)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2634867a4b390853)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2634867a4b390853)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2634867a4b390853)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2634867a4b390853)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2634867a4b390853)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2634867a4b390853)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2634867a4b390853)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2634867a4b390853)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2634867a4b390853)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2634867a4b390853)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2634867a4b390853)]
    fn rust_2634867a4b390853(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2634867a4b390853"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2634867a4b390853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2634867A4B390853,
        GROUP_NAME,
        "count_rust_steps_a_za_z0_2634867a4b390853"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2634867a4b390853)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2634867a4b390853)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2634867a4b390853)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2634867a4b390853)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2634867a4b390853)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2634867a4b390853)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2634867a4b390853)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2634867a4b390853)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2634867a4b390853)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2634867a4b390853)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2634867a4b390853)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2634867a4b390853)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2634867a4b390853)]
    fn reference_2634867a4b390853(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2634867a4b390853"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0652b890f749351c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0652B890F749351C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0652b890f749351c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0652b890f749351c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0652b890f749351c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0652b890f749351c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0652b890f749351c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0652b890f749351c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0652b890f749351c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0652b890f749351c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0652b890f749351c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0652b890f749351c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0652b890f749351c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0652b890f749351c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0652b890f749351c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0652b890f749351c)]
    fn rust_0652b890f749351c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0652b890f749351c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0652b890f749351c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0652B890F749351C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0652b890f749351c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0652b890f749351c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0652b890f749351c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0652b890f749351c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0652b890f749351c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0652b890f749351c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0652b890f749351c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0652b890f749351c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0652b890f749351c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0652b890f749351c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0652b890f749351c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0652b890f749351c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0652b890f749351c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0652b890f749351c)]
    fn reference_0652b890f749351c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0652b890f749351c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_494052caab917845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_494052CAAB917845,
        GROUP_NAME,
        "count_rust_please_retry_in_0_494052caab917845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_494052caab917845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_494052caab917845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_494052caab917845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_494052caab917845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_494052caab917845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_494052caab917845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_494052caab917845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_494052caab917845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_494052caab917845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_494052caab917845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_494052caab917845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_494052caab917845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_494052caab917845)]
    fn rust_494052caab917845(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_494052caab917845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_494052caab917845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_494052CAAB917845,
        GROUP_NAME,
        "count_rust_please_retry_in_0_494052caab917845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_494052caab917845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_494052caab917845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_494052caab917845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_494052caab917845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_494052caab917845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_494052caab917845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_494052caab917845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_494052caab917845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_494052caab917845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_494052caab917845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_494052caab917845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_494052caab917845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_494052caab917845)]
    fn reference_494052caab917845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_494052caab917845"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54ebe98ebf635321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54EBE98EBF635321,
        GROUP_NAME,
        "count_rust_secret_a_za_z0_54ebe98ebf635321"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54ebe98ebf635321)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54ebe98ebf635321)]
    fn rust_54ebe98ebf635321(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54ebe98ebf635321"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54ebe98ebf635321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54EBE98EBF635321,
        GROUP_NAME,
        "count_rust_secret_a_za_z0_54ebe98ebf635321"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54ebe98ebf635321)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54ebe98ebf635321)]
    fn reference_54ebe98ebf635321(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54ebe98ebf635321"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5949c116ab40217f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5949C116AB40217F,
        GROUP_NAME,
        "count_rust_a_za_z_5949c116ab40217f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5949c116ab40217f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5949c116ab40217f)]
    fn rust_5949c116ab40217f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5949c116ab40217f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5949c116ab40217f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5949C116AB40217F,
        GROUP_NAME,
        "count_rust_a_za_z_5949c116ab40217f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5949c116ab40217f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5949c116ab40217f)]
    fn reference_5949c116ab40217f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5949c116ab40217f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7453314886041ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7453314886041ACE,
        GROUP_NAME,
        "count_rust_part_0_9_7453314886041ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7453314886041ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7453314886041ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7453314886041ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7453314886041ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7453314886041ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7453314886041ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7453314886041ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7453314886041ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7453314886041ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7453314886041ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7453314886041ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7453314886041ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7453314886041ace)]
    fn rust_7453314886041ace(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7453314886041ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7453314886041ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7453314886041ACE,
        GROUP_NAME,
        "count_rust_part_0_9_7453314886041ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7453314886041ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7453314886041ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7453314886041ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7453314886041ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7453314886041ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7453314886041ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7453314886041ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7453314886041ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7453314886041ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7453314886041ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7453314886041ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7453314886041ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7453314886041ace)]
    fn reference_7453314886041ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7453314886041ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7674838aa9b32446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7674838AA9B32446, GROUP_NAME, "count_rust_a_z_7674838aa9b32446")]
    #[bench::empty(args = (0usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7674838aa9b32446)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7674838aa9b32446)]
    fn rust_7674838aa9b32446(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7674838aa9b32446"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7674838aa9b32446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7674838AA9B32446,
        GROUP_NAME,
        "count_rust_a_z_7674838aa9b32446"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7674838aa9b32446)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7674838aa9b32446)]
    fn reference_7674838aa9b32446(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7674838aa9b32446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fc41e18728e3b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FC41E18728E3B32,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9fc41e18728e3b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fc41e18728e3b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fc41e18728e3b32)]
    fn rust_9fc41e18728e3b32(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fc41e18728e3b32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fc41e18728e3b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FC41E18728E3B32,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9fc41e18728e3b32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fc41e18728e3b32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fc41e18728e3b32)]
    fn reference_9fc41e18728e3b32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fc41e18728e3b32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8f69bd7ae1fe330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8F69BD7AE1FE330,
        GROUP_NAME,
        "count_rust_a_za_z_d8f69bd7ae1fe330"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8f69bd7ae1fe330)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8f69bd7ae1fe330)]
    fn rust_d8f69bd7ae1fe330(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8f69bd7ae1fe330"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8f69bd7ae1fe330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8F69BD7AE1FE330,
        GROUP_NAME,
        "count_rust_a_za_z_d8f69bd7ae1fe330"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8f69bd7ae1fe330)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8f69bd7ae1fe330)]
    fn reference_d8f69bd7ae1fe330(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8f69bd7ae1fe330"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff6edce3015a792d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF6EDCE3015A792D,
        GROUP_NAME,
        "count_rust_a_f0_9_ff6edce3015a792d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff6edce3015a792d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff6edce3015a792d)]
    fn rust_ff6edce3015a792d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff6edce3015a792d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff6edce3015a792d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF6EDCE3015A792D,
        GROUP_NAME,
        "count_rust_a_f0_9_ff6edce3015a792d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff6edce3015a792d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff6edce3015a792d)]
    fn reference_ff6edce3015a792d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff6edce3015a792d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6ccf6864e7cfc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6CCF6864E7CFC65,
        GROUP_NAME,
        "count_rust_u_0_9a_za_a6ccf6864e7cfc65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6ccf6864e7cfc65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6ccf6864e7cfc65)]
    fn rust_a6ccf6864e7cfc65(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6ccf6864e7cfc65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6ccf6864e7cfc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6CCF6864E7CFC65,
        GROUP_NAME,
        "count_rust_u_0_9a_za_a6ccf6864e7cfc65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6ccf6864e7cfc65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6ccf6864e7cfc65)]
    fn reference_a6ccf6864e7cfc65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6ccf6864e7cfc65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d972bdc09517b6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D972BDC09517B6C,
        GROUP_NAME,
        "count_rust_videoid_a_za_z0_5d972bdc09517b6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d972bdc09517b6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d972bdc09517b6c)]
    fn rust_5d972bdc09517b6c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d972bdc09517b6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d972bdc09517b6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D972BDC09517B6C,
        GROUP_NAME,
        "count_rust_videoid_a_za_z0_5d972bdc09517b6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d972bdc09517b6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d972bdc09517b6c)]
    fn reference_5d972bdc09517b6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d972bdc09517b6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80731170ade175d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80731170ADE175D4,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_80731170ade175d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80731170ade175d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80731170ade175d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80731170ade175d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80731170ade175d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80731170ade175d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80731170ade175d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80731170ade175d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80731170ade175d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80731170ade175d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80731170ade175d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80731170ade175d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80731170ade175d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80731170ade175d4)]
    fn rust_80731170ade175d4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80731170ade175d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80731170ade175d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80731170ADE175D4,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_80731170ade175d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80731170ade175d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80731170ade175d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80731170ade175d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80731170ade175d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80731170ade175d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80731170ade175d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80731170ade175d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80731170ade175d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80731170ade175d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80731170ade175d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80731170ade175d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80731170ade175d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80731170ade175d4)]
    fn reference_80731170ade175d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80731170ade175d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e970fd9b084e70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E970FD9B084E70E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_3e970fd9b084e70e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e970fd9b084e70e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e970fd9b084e70e)]
    fn rust_3e970fd9b084e70e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e970fd9b084e70e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e970fd9b084e70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E970FD9B084E70E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_3e970fd9b084e70e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e970fd9b084e70e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e970fd9b084e70e)]
    fn reference_3e970fd9b084e70e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e970fd9b084e70e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_736823740031beb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_736823740031BEB5,
        GROUP_NAME,
        "count_rust_a_za_z_a_736823740031beb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_736823740031beb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_736823740031beb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_736823740031beb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_736823740031beb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_736823740031beb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_736823740031beb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_736823740031beb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_736823740031beb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_736823740031beb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_736823740031beb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_736823740031beb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_736823740031beb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_736823740031beb5)]
    fn rust_736823740031beb5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_736823740031beb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_736823740031beb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_736823740031BEB5,
        GROUP_NAME,
        "count_rust_a_za_z_a_736823740031beb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_736823740031beb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_736823740031beb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_736823740031beb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_736823740031beb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_736823740031beb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_736823740031beb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_736823740031beb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_736823740031beb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_736823740031beb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_736823740031beb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_736823740031beb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_736823740031beb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_736823740031beb5)]
    fn reference_736823740031beb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_736823740031beb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_292812e74c85d10f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_292812E74C85D10F,
        GROUP_NAME,
        "count_rust_github_pat_a_za_292812e74c85d10f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_292812e74c85d10f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_292812e74c85d10f)]
    fn rust_292812e74c85d10f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_292812e74c85d10f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_292812e74c85d10f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_292812E74C85D10F,
        GROUP_NAME,
        "count_rust_github_pat_a_za_292812e74c85d10f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_292812e74c85d10f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_292812e74c85d10f)]
    fn reference_292812e74c85d10f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_292812e74c85d10f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_437f3581b76e6a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_437F3581B76E6A87,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_437f3581b76e6a87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_437f3581b76e6a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_437f3581b76e6a87)]
    fn rust_437f3581b76e6a87(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_437f3581b76e6a87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_437f3581b76e6a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_437F3581B76E6A87,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_437f3581b76e6a87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_437f3581b76e6a87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_437f3581b76e6a87)]
    fn reference_437f3581b76e6a87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_437f3581b76e6a87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_478535d76d941d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_478535D76D941D96,
        GROUP_NAME,
        "count_rust_ghp_a_za_z0_478535d76d941d96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_478535d76d941d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_478535d76d941d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_478535d76d941d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_478535d76d941d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_478535d76d941d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_478535d76d941d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_478535d76d941d96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_478535d76d941d96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_478535d76d941d96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_478535d76d941d96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_478535d76d941d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_478535d76d941d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_478535d76d941d96)]
    fn rust_478535d76d941d96(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_478535d76d941d96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_478535d76d941d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_478535D76D941D96,
        GROUP_NAME,
        "count_rust_ghp_a_za_z0_478535d76d941d96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_478535d76d941d96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_478535d76d941d96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_478535d76d941d96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_478535d76d941d96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_478535d76d941d96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_478535d76d941d96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_478535d76d941d96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_478535d76d941d96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_478535d76d941d96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_478535d76d941d96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_478535d76d941d96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_478535d76d941d96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_478535d76d941d96)]
    fn reference_478535d76d941d96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_478535d76d941d96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d184bc85882cc71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D184BC85882CC71, GROUP_NAME, "count_rust_0_9_4_4d184bc85882cc71")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d184bc85882cc71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d184bc85882cc71)]
    fn rust_4d184bc85882cc71(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d184bc85882cc71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d184bc85882cc71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D184BC85882CC71,
        GROUP_NAME,
        "count_rust_0_9_4_4d184bc85882cc71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d184bc85882cc71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d184bc85882cc71)]
    fn reference_4d184bc85882cc71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d184bc85882cc71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_522356ec0dee5017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_522356EC0DEE5017,
        GROUP_NAME,
        "count_rust_kandev_pat_a_za_522356ec0dee5017"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::space_run(args = (8usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::alternating(args = (10usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_522356ec0dee5017)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_522356ec0dee5017)]
    fn rust_522356ec0dee5017(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_522356ec0dee5017"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_522356ec0dee5017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_522356EC0DEE5017,
        GROUP_NAME,
        "count_rust_kandev_pat_a_za_522356ec0dee5017"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_522356ec0dee5017)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_522356ec0dee5017)]
    fn reference_522356ec0dee5017(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_522356ec0dee5017"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95a2be322779aa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95A2BE322779AA50,
        GROUP_NAME,
        "count_rust_https_p_scdn_co_95a2be322779aa50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95a2be322779aa50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95a2be322779aa50)]
    fn rust_95a2be322779aa50(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95a2be322779aa50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95a2be322779aa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95A2BE322779AA50,
        GROUP_NAME,
        "count_rust_https_p_scdn_co_95a2be322779aa50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95a2be322779aa50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95a2be322779aa50)]
    fn reference_95a2be322779aa50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95a2be322779aa50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5dd030564a2fa84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5DD030564A2FA84,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_a5dd030564a2fa84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5dd030564a2fa84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5dd030564a2fa84)]
    fn rust_a5dd030564a2fa84(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5dd030564a2fa84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5dd030564a2fa84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5DD030564A2FA84,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_a5dd030564a2fa84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5dd030564a2fa84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5dd030564a2fa84)]
    fn reference_a5dd030564a2fa84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5dd030564a2fa84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a99613b0c86bedac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A99613B0C86BEDAC, GROUP_NAME, "count_rust_0_9_a99613b0c86bedac")]
    #[bench::empty(args = (0usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a99613b0c86bedac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a99613b0c86bedac)]
    fn rust_a99613b0c86bedac(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a99613b0c86bedac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a99613b0c86bedac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A99613B0C86BEDAC,
        GROUP_NAME,
        "count_rust_0_9_a99613b0c86bedac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a99613b0c86bedac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a99613b0c86bedac)]
    fn reference_a99613b0c86bedac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a99613b0c86bedac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_503fa83e88baa281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_503FA83E88BAA281,
        GROUP_NAME,
        "count_rust_0_9_smhdwy_503fa83e88baa281"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::space_run(args = (8usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::alternating(args = (10usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_503fa83e88baa281)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_503fa83e88baa281)]
    fn rust_503fa83e88baa281(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_503fa83e88baa281"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_503fa83e88baa281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_503FA83E88BAA281,
        GROUP_NAME,
        "count_rust_0_9_smhdwy_503fa83e88baa281"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_503fa83e88baa281)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_503fa83e88baa281)]
    fn reference_503fa83e88baa281(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_503fa83e88baa281"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34cdfff874dcc54a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34CDFFF874DCC54A,
        GROUP_NAME,
        "count_rust_speed_0_9_a_34cdfff874dcc54a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34cdfff874dcc54a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34cdfff874dcc54a)]
    fn rust_34cdfff874dcc54a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34cdfff874dcc54a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34cdfff874dcc54a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34CDFFF874DCC54A,
        GROUP_NAME,
        "count_rust_speed_0_9_a_34cdfff874dcc54a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34cdfff874dcc54a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34cdfff874dcc54a)]
    fn reference_34cdfff874dcc54a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34cdfff874dcc54a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33085ff79a06dc30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33085FF79A06DC30,
        GROUP_NAME,
        "count_rust_a_za_z0_9_33085ff79a06dc30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33085ff79a06dc30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33085ff79a06dc30)]
    fn rust_33085ff79a06dc30(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33085ff79a06dc30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33085ff79a06dc30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33085FF79A06DC30,
        GROUP_NAME,
        "count_rust_a_za_z0_9_33085ff79a06dc30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33085ff79a06dc30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33085ff79a06dc30)]
    fn reference_33085ff79a06dc30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33085ff79a06dc30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a846f99524c212af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A846F99524C212AF,
        GROUP_NAME,
        "count_rust_p_a_za_z1_a846f99524c212af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a846f99524c212af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a846f99524c212af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a846f99524c212af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a846f99524c212af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a846f99524c212af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a846f99524c212af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a846f99524c212af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a846f99524c212af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a846f99524c212af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a846f99524c212af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a846f99524c212af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a846f99524c212af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a846f99524c212af)]
    fn rust_a846f99524c212af(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a846f99524c212af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a846f99524c212af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A846F99524C212AF,
        GROUP_NAME,
        "count_rust_p_a_za_z1_a846f99524c212af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a846f99524c212af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a846f99524c212af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a846f99524c212af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a846f99524c212af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a846f99524c212af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a846f99524c212af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a846f99524c212af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a846f99524c212af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a846f99524c212af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a846f99524c212af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a846f99524c212af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a846f99524c212af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a846f99524c212af)]
    fn reference_a846f99524c212af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a846f99524c212af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baae5cbd3350815f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BAAE5CBD3350815F, GROUP_NAME, "count_rust_0_9_baae5cbd3350815f")]
    #[bench::empty(args = (0usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baae5cbd3350815f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baae5cbd3350815f)]
    fn rust_baae5cbd3350815f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baae5cbd3350815f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baae5cbd3350815f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAAE5CBD3350815F,
        GROUP_NAME,
        "count_rust_0_9_baae5cbd3350815f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baae5cbd3350815f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baae5cbd3350815f)]
    fn reference_baae5cbd3350815f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baae5cbd3350815f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e03923bf1ff8e5cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E03923BF1FF8E5CD,
        GROUP_NAME,
        "count_rust_a_z0_9_e03923bf1ff8e5cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e03923bf1ff8e5cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e03923bf1ff8e5cd)]
    fn rust_e03923bf1ff8e5cd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e03923bf1ff8e5cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e03923bf1ff8e5cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E03923BF1FF8E5CD,
        GROUP_NAME,
        "count_rust_a_z0_9_e03923bf1ff8e5cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e03923bf1ff8e5cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e03923bf1ff8e5cd)]
    fn reference_e03923bf1ff8e5cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e03923bf1ff8e5cd"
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
                criterion::BenchmarkId::new(RUST_D984FC4708E2BC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d984fc4708e2bc96(regime);
                    bencher.iter(|| rust_d984fc4708e2bc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D984FC4708E2BC96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d984fc4708e2bc96(regime);
                    bencher.iter(|| reference_d984fc4708e2bc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE12630DCB34B037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de12630dcb34b037(regime);
                    bencher.iter(|| rust_de12630dcb34b037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE12630DCB34B037.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de12630dcb34b037(regime);
                    bencher.iter(|| reference_de12630dcb34b037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FB33E62373FBC2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fb33e62373fbc2b(regime);
                    bencher.iter(|| rust_4fb33e62373fbc2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FB33E62373FBC2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fb33e62373fbc2b(regime);
                    bencher.iter(|| reference_4fb33e62373fbc2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2634867A4B390853.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2634867a4b390853(regime);
                    bencher.iter(|| rust_2634867a4b390853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2634867A4B390853.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2634867a4b390853(regime);
                    bencher.iter(|| reference_2634867a4b390853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0652B890F749351C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0652b890f749351c(regime);
                    bencher.iter(|| rust_0652b890f749351c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0652B890F749351C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0652b890f749351c(regime);
                    bencher.iter(|| reference_0652b890f749351c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_494052CAAB917845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_494052caab917845(regime);
                    bencher.iter(|| rust_494052caab917845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_494052CAAB917845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_494052caab917845(regime);
                    bencher.iter(|| reference_494052caab917845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54EBE98EBF635321.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54ebe98ebf635321(regime);
                    bencher.iter(|| rust_54ebe98ebf635321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54EBE98EBF635321.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54ebe98ebf635321(regime);
                    bencher.iter(|| reference_54ebe98ebf635321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5949C116AB40217F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5949c116ab40217f(regime);
                    bencher.iter(|| rust_5949c116ab40217f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5949C116AB40217F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5949c116ab40217f(regime);
                    bencher.iter(|| reference_5949c116ab40217f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7453314886041ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7453314886041ace(regime);
                    bencher.iter(|| rust_7453314886041ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7453314886041ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7453314886041ace(regime);
                    bencher.iter(|| reference_7453314886041ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7674838AA9B32446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7674838aa9b32446(regime);
                    bencher.iter(|| rust_7674838aa9b32446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7674838AA9B32446.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7674838aa9b32446(regime);
                    bencher.iter(|| reference_7674838aa9b32446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FC41E18728E3B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fc41e18728e3b32(regime);
                    bencher.iter(|| rust_9fc41e18728e3b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FC41E18728E3B32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fc41e18728e3b32(regime);
                    bencher.iter(|| reference_9fc41e18728e3b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8F69BD7AE1FE330.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8f69bd7ae1fe330(regime);
                    bencher.iter(|| rust_d8f69bd7ae1fe330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8F69BD7AE1FE330.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8f69bd7ae1fe330(regime);
                    bencher.iter(|| reference_d8f69bd7ae1fe330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF6EDCE3015A792D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff6edce3015a792d(regime);
                    bencher.iter(|| rust_ff6edce3015a792d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF6EDCE3015A792D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff6edce3015a792d(regime);
                    bencher.iter(|| reference_ff6edce3015a792d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6CCF6864E7CFC65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6ccf6864e7cfc65(regime);
                    bencher.iter(|| rust_a6ccf6864e7cfc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6CCF6864E7CFC65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6ccf6864e7cfc65(regime);
                    bencher.iter(|| reference_a6ccf6864e7cfc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D972BDC09517B6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d972bdc09517b6c(regime);
                    bencher.iter(|| rust_5d972bdc09517b6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D972BDC09517B6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d972bdc09517b6c(regime);
                    bencher.iter(|| reference_5d972bdc09517b6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80731170ADE175D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80731170ade175d4(regime);
                    bencher.iter(|| rust_80731170ade175d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80731170ADE175D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80731170ade175d4(regime);
                    bencher.iter(|| reference_80731170ade175d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E970FD9B084E70E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e970fd9b084e70e(regime);
                    bencher.iter(|| rust_3e970fd9b084e70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E970FD9B084E70E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e970fd9b084e70e(regime);
                    bencher.iter(|| reference_3e970fd9b084e70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_736823740031BEB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_736823740031beb5(regime);
                    bencher.iter(|| rust_736823740031beb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_736823740031BEB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_736823740031beb5(regime);
                    bencher.iter(|| reference_736823740031beb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_292812E74C85D10F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_292812e74c85d10f(regime);
                    bencher.iter(|| rust_292812e74c85d10f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_292812E74C85D10F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_292812e74c85d10f(regime);
                    bencher.iter(|| reference_292812e74c85d10f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_437F3581B76E6A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_437f3581b76e6a87(regime);
                    bencher.iter(|| rust_437f3581b76e6a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_437F3581B76E6A87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_437f3581b76e6a87(regime);
                    bencher.iter(|| reference_437f3581b76e6a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_478535D76D941D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_478535d76d941d96(regime);
                    bencher.iter(|| rust_478535d76d941d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_478535D76D941D96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_478535d76d941d96(regime);
                    bencher.iter(|| reference_478535d76d941d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D184BC85882CC71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d184bc85882cc71(regime);
                    bencher.iter(|| rust_4d184bc85882cc71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D184BC85882CC71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d184bc85882cc71(regime);
                    bencher.iter(|| reference_4d184bc85882cc71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_522356EC0DEE5017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_522356ec0dee5017(regime);
                    bencher.iter(|| rust_522356ec0dee5017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_522356EC0DEE5017.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_522356ec0dee5017(regime);
                    bencher.iter(|| reference_522356ec0dee5017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95A2BE322779AA50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95a2be322779aa50(regime);
                    bencher.iter(|| rust_95a2be322779aa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95A2BE322779AA50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95a2be322779aa50(regime);
                    bencher.iter(|| reference_95a2be322779aa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5DD030564A2FA84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5dd030564a2fa84(regime);
                    bencher.iter(|| rust_a5dd030564a2fa84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5DD030564A2FA84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5dd030564a2fa84(regime);
                    bencher.iter(|| reference_a5dd030564a2fa84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A99613B0C86BEDAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a99613b0c86bedac(regime);
                    bencher.iter(|| rust_a99613b0c86bedac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A99613B0C86BEDAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a99613b0c86bedac(regime);
                    bencher.iter(|| reference_a99613b0c86bedac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_503FA83E88BAA281.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_503fa83e88baa281(regime);
                    bencher.iter(|| rust_503fa83e88baa281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_503FA83E88BAA281.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_503fa83e88baa281(regime);
                    bencher.iter(|| reference_503fa83e88baa281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34CDFFF874DCC54A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34cdfff874dcc54a(regime);
                    bencher.iter(|| rust_34cdfff874dcc54a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34CDFFF874DCC54A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34cdfff874dcc54a(regime);
                    bencher.iter(|| reference_34cdfff874dcc54a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33085FF79A06DC30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33085ff79a06dc30(regime);
                    bencher.iter(|| rust_33085ff79a06dc30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33085FF79A06DC30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33085ff79a06dc30(regime);
                    bencher.iter(|| reference_33085ff79a06dc30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A846F99524C212AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a846f99524c212af(regime);
                    bencher.iter(|| rust_a846f99524c212af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A846F99524C212AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a846f99524c212af(regime);
                    bencher.iter(|| reference_a846f99524c212af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAAE5CBD3350815F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baae5cbd3350815f(regime);
                    bencher.iter(|| rust_baae5cbd3350815f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAAE5CBD3350815F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baae5cbd3350815f(regime);
                    bencher.iter(|| reference_baae5cbd3350815f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E03923BF1FF8E5CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e03923bf1ff8e5cd(regime);
                    bencher.iter(|| rust_e03923bf1ff8e5cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E03923BF1FF8E5CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e03923bf1ff8e5cd(regime);
                    bencher.iter(|| reference_e03923bf1ff8e5cd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D984FC4708E2BC96 , REFERENCE_D984FC4708E2BC96 , RUST_DE12630DCB34B037 , REFERENCE_DE12630DCB34B037 , RUST_4FB33E62373FBC2B , REFERENCE_4FB33E62373FBC2B , RUST_2634867A4B390853 , REFERENCE_2634867A4B390853 , RUST_0652B890F749351C , REFERENCE_0652B890F749351C , RUST_494052CAAB917845 , REFERENCE_494052CAAB917845 , RUST_54EBE98EBF635321 , REFERENCE_54EBE98EBF635321 , RUST_5949C116AB40217F , REFERENCE_5949C116AB40217F , RUST_7453314886041ACE , REFERENCE_7453314886041ACE , RUST_7674838AA9B32446 , REFERENCE_7674838AA9B32446 , RUST_9FC41E18728E3B32 , REFERENCE_9FC41E18728E3B32 , RUST_D8F69BD7AE1FE330 , REFERENCE_D8F69BD7AE1FE330 , RUST_FF6EDCE3015A792D , REFERENCE_FF6EDCE3015A792D , RUST_A6CCF6864E7CFC65 , REFERENCE_A6CCF6864E7CFC65 , RUST_5D972BDC09517B6C , REFERENCE_5D972BDC09517B6C , RUST_80731170ADE175D4 , REFERENCE_80731170ADE175D4 , RUST_3E970FD9B084E70E , REFERENCE_3E970FD9B084E70E , RUST_736823740031BEB5 , REFERENCE_736823740031BEB5 , RUST_292812E74C85D10F , REFERENCE_292812E74C85D10F , RUST_437F3581B76E6A87 , REFERENCE_437F3581B76E6A87 , RUST_478535D76D941D96 , REFERENCE_478535D76D941D96 , RUST_4D184BC85882CC71 , REFERENCE_4D184BC85882CC71 , RUST_522356EC0DEE5017 , REFERENCE_522356EC0DEE5017 , RUST_95A2BE322779AA50 , REFERENCE_95A2BE322779AA50 , RUST_A5DD030564A2FA84 , REFERENCE_A5DD030564A2FA84 , RUST_A99613B0C86BEDAC , REFERENCE_A99613B0C86BEDAC , RUST_503FA83E88BAA281 , REFERENCE_503FA83E88BAA281 , RUST_34CDFFF874DCC54A , REFERENCE_34CDFFF874DCC54A , RUST_33085FF79A06DC30 , REFERENCE_33085FF79A06DC30 , RUST_A846F99524C212AF , REFERENCE_A846F99524C212AF , RUST_BAAE5CBD3350815F , REFERENCE_BAAE5CBD3350815F , RUST_E03923BF1FF8E5CD , REFERENCE_E03923BF1FF8E5CD] , } , } ,);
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
