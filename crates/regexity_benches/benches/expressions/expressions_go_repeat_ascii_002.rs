//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_002";
regexity::regex!(Native0, " \\([0-9]+\\)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, " \\([0-9]+\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "v[0-9]+\\.[0-9]+", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "v[0-9]+\\.[0-9]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "-[0-9]+-g[0-9a-f]{7,}", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "-[0-9]+-g[0-9a-f]{7,}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "requires go[0-9]+\\.[0-9]+ or later", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "requires go[0-9]+\\.[0-9]+ or later", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(C\\)+", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(C\\)+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\n\\n+", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\n\\n+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(R\\)+", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(R\\)+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(TM\\)+", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(TM\\)+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "//+", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "//+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "glptt-[0-9a-f]{40}", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "glptt-[0-9a-f]{40}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "glrt-[0-9a-zA-Z_\\-]{20}", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "glrt-[0-9a-zA-Z_\\-]{20}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "glft-[0-9a-zA-Z_\\-]{20}", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "glft-[0-9a-zA-Z_\\-]{20}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "glimt-[0-9a-zA-Z_\\-]{25}", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "glimt-[0-9a-zA-Z_\\-]{25}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "glsoat-[0-9a-zA-Z_\\-]{20}", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "glsoat-[0-9a-zA-Z_\\-]{20}", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "_gitlab_session=[0-9a-z]{32}", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "_gitlab_session=[0-9a-z]{32}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "_nomad-check-[0-9a-f]{64}", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "_nomad-check-[0-9a-f]{64}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "gloas-[0-9a-zA-Z_\\-]{64}", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "gloas-[0-9a-zA-Z_\\-]{64}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "gldt-[0-9a-zA-Z_\\-]{20}", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "gldt-[0-9a-zA-Z_\\-]{20}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "glffct-[0-9a-zA-Z_\\-]{20}", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "glffct-[0-9a-zA-Z_\\-]{20}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "glagent-[0-9a-zA-Z_\\-]{50}", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "glagent-[0-9a-zA-Z_\\-]{50}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\x1B\\[[0-9;]*[a-zA-Z]", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\x1B\\[[0-9;]*[a-zA-Z]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\(0[0-9a-fx, ]*\\)", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\(0[0-9a-fx, ]*\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\$\\{?([a-zA-Z][a-zA-Z0-9_]+)\\}?", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\$\\{?([a-zA-Z][a-zA-Z0-9_]+)\\}?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/v2/sql/?", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/v2/sql/?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[\t ]+", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\t ]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[:/\\.A-Za-z0-9_-]+", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[:/\\.A-Za-z0-9_-]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[\t\n ]+", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[\t\n ]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[[:cntrl:]]+", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[[:cntrl:]]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[ :]+", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[ :]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[0-9]+", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[0-9]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[,:]+", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[,:]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 164usize,
        id: "e81e45100cb579a9",
        pattern: " \\([0-9]+\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/feature/taildrop/taildrop.go",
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
        index: 13873usize,
        id: "3f314546ba19fbb3",
        pattern: "v[0-9]+\\.[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/proxy/ipvs/ipset/ipset.go",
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
        index: 15690usize,
        id: "48ec4cc7ce5f2be2",
        pattern: "-[0-9]+-g[0-9a-f]{7,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L36",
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
        index: 15729usize,
        id: "a1f5bf52a7b54bde",
        pattern: "requires go[0-9]+\\.[0-9]+ or later",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/compile/internal/noder/irgen.go#L24",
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
        index: 16316usize,
        id: "3fcfd2ca90667b22",
        pattern: "\\(C\\)+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L349",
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
        index: 8085usize,
        id: "44131db76b5d86ea",
        pattern: "\\n\\n+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/sqlcon/dockertest/test_helper.go",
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
        index: 16314usize,
        id: "c55ad9595d6ab6b3",
        pattern: "\\(R\\)+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L347",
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
        index: 16315usize,
        id: "d2260f30ae51f962",
        pattern: "\\(TM\\)+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L348",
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
        index: 15795usize,
        id: "eed41017e7153798",
        pattern: "//+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pegasus-isi/pegasus/blob/c24a7ab17f8288efa0da1ec249877ef3e203f782/packages/pegasus-transfer/internal/model/url.go#L34",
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
        index: 16436usize,
        id: "009ec94ba0f497db",
        pattern: "glptt-[0-9a-f]{40}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L235",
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
        index: 16438usize,
        id: "02d19e66343eb571",
        pattern: "glrt-[0-9a-zA-Z_\\-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L273",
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
        index: 16428usize,
        id: "29a03bcae0b9b0f5",
        pattern: "glft-[0-9a-zA-Z_\\-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L98",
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
        index: 16429usize,
        id: "3c49dab251cb5744",
        pattern: "glimt-[0-9a-zA-Z_\\-]{25}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L111",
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
        index: 16440usize,
        id: "4abb05a5de781e46",
        pattern: "glsoat-[0-9a-zA-Z_\\-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L307",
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
        index: 16441usize,
        id: "7bdcfa445ece5dd8",
        pattern: "_gitlab_session=[0-9a-z]{32}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L321",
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
        index: 13025usize,
        id: "8653ed06c988101f",
        pattern: "_nomad-check-[0-9a-f]{64}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/agent/consul/service_client.go",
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
        index: 16432usize,
        id: "8c1cfa6626f7f364",
        pattern: "gloas-[0-9a-zA-Z_\\-]{64}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L161",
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
        index: 16426usize,
        id: "91d19ec3686500a3",
        pattern: "gldt-[0-9a-zA-Z_\\-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L69",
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
        index: 16427usize,
        id: "95332d3451bbfc86",
        pattern: "glffct-[0-9a-zA-Z_\\-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L85",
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
        index: 16431usize,
        id: "9df5b3ff6b0d7be5",
        pattern: "glagent-[0-9a-zA-Z_\\-]{50}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L148",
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
        index: 16425usize,
        id: "e4db772c0a8da903",
        pattern: "glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L55",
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
        index: 8408usize,
        id: "98d7f43ede86b954",
        pattern: "\\x1B\\[[0-9;]*[a-zA-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/output/output.go",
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
        index: 6501usize,
        id: "f3dfe46d412f0e7a",
        pattern: "\\(0[0-9a-fx, ]*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/etcd-io/etcd/blob/23a4e406a2e70a807486b4c40a9e24da493886bf/client/pkg/testutil/leak.go",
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
        index: 15794usize,
        id: "49f157c56143e676",
        pattern: "\\$\\{?([a-zA-Z][a-zA-Z0-9_]+)\\}?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pegasus-isi/pegasus/blob/c24a7ab17f8288efa0da1ec249877ef3e203f782/packages/pegasus-transfer/internal/model/url.go#L19",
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
        index: 15789usize,
        id: "00647b4370d1aadb",
        pattern: "/v2/sql/?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rilldata/rill/blob/6b5ceb340b7ef6fee9441c0f08c376df79d82f80/runtime/drivers/druid/native_query.go#L18",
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
        index: 5277usize,
        id: "0229fe64f6b6cdeb",
        pattern: "[\t ]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 5529usize,
        id: "4c47b58c55e476e7",
        pattern: "[:/\\.A-Za-z0-9_-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/internal/debug/api.go",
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
        index: 5276usize,
        id: "8546fd540db8d9bb",
        pattern: "[\t\n ]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/var_init.go",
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
        index: 5611usize,
        id: "928c8009f39beb49",
        pattern: "[[:cntrl:]]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 5294usize,
        id: "94d1afaa35e857c8",
        pattern: "[ :]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/lustre2/lustre2.go",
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
        index: 15790usize,
        id: "993b52054ea0f8d4",
        pattern: "[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jotego/jtcores/blob/ebcfa6cd61c1a59be351fcebef6511fdcdb4d1d7/modules/jtframe/src/jtframe/mra/romsort.go#L82",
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
        index: 5418usize,
        id: "a006cf892c05202c",
        pattern: "[,:]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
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
    fn setup_rust_e81e45100cb579a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E81E45100CB579A9, GROUP_NAME, "count_rust_0_9_e81e45100cb579a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e81e45100cb579a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e81e45100cb579a9)]
    fn rust_e81e45100cb579a9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e81e45100cb579a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e81e45100cb579a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E81E45100CB579A9,
        GROUP_NAME,
        "count_rust_0_9_e81e45100cb579a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e81e45100cb579a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e81e45100cb579a9)]
    fn reference_e81e45100cb579a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e81e45100cb579a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f314546ba19fbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F314546BA19FBB3,
        GROUP_NAME,
        "count_rust_v_0_9_0_3f314546ba19fbb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f314546ba19fbb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f314546ba19fbb3)]
    fn rust_3f314546ba19fbb3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f314546ba19fbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f314546ba19fbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F314546BA19FBB3,
        GROUP_NAME,
        "count_rust_v_0_9_0_3f314546ba19fbb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f314546ba19fbb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f314546ba19fbb3)]
    fn reference_3f314546ba19fbb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f314546ba19fbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48ec4cc7ce5f2be2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48EC4CC7CE5F2BE2,
        GROUP_NAME,
        "count_rust_0_9_g_0_48ec4cc7ce5f2be2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48ec4cc7ce5f2be2)]
    fn rust_48ec4cc7ce5f2be2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48ec4cc7ce5f2be2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48ec4cc7ce5f2be2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48EC4CC7CE5F2BE2,
        GROUP_NAME,
        "count_rust_0_9_g_0_48ec4cc7ce5f2be2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48ec4cc7ce5f2be2)]
    fn reference_48ec4cc7ce5f2be2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48ec4cc7ce5f2be2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1f5bf52a7b54bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1F5BF52A7B54BDE,
        GROUP_NAME,
        "count_rust_requires_go_0_9_a1f5bf52a7b54bde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1f5bf52a7b54bde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1f5bf52a7b54bde)]
    fn rust_a1f5bf52a7b54bde(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1f5bf52a7b54bde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1f5bf52a7b54bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1F5BF52A7B54BDE,
        GROUP_NAME,
        "count_rust_requires_go_0_9_a1f5bf52a7b54bde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1f5bf52a7b54bde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1f5bf52a7b54bde)]
    fn reference_a1f5bf52a7b54bde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1f5bf52a7b54bde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fcfd2ca90667b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FCFD2CA90667B22, GROUP_NAME, "count_rust_c_3fcfd2ca90667b22")]
    #[bench::empty(args = (0usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fcfd2ca90667b22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fcfd2ca90667b22)]
    fn rust_3fcfd2ca90667b22(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fcfd2ca90667b22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fcfd2ca90667b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FCFD2CA90667B22,
        GROUP_NAME,
        "count_rust_c_3fcfd2ca90667b22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fcfd2ca90667b22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fcfd2ca90667b22)]
    fn reference_3fcfd2ca90667b22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fcfd2ca90667b22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44131db76b5d86ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44131DB76B5D86EA, GROUP_NAME, "count_rust_n_n_44131db76b5d86ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44131db76b5d86ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44131db76b5d86ea)]
    fn rust_44131db76b5d86ea(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44131db76b5d86ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44131db76b5d86ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44131DB76B5D86EA,
        GROUP_NAME,
        "count_rust_n_n_44131db76b5d86ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44131db76b5d86ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44131db76b5d86ea)]
    fn reference_44131db76b5d86ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44131db76b5d86ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c55ad9595d6ab6b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C55AD9595D6AB6B3, GROUP_NAME, "count_rust_r_c55ad9595d6ab6b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c55ad9595d6ab6b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c55ad9595d6ab6b3)]
    fn rust_c55ad9595d6ab6b3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c55ad9595d6ab6b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c55ad9595d6ab6b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C55AD9595D6AB6B3,
        GROUP_NAME,
        "count_rust_r_c55ad9595d6ab6b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c55ad9595d6ab6b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c55ad9595d6ab6b3)]
    fn reference_c55ad9595d6ab6b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c55ad9595d6ab6b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2260f30ae51f962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D2260F30AE51F962, GROUP_NAME, "count_rust_tm_d2260f30ae51f962")]
    #[bench::empty(args = (0usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2260f30ae51f962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2260f30ae51f962)]
    fn rust_d2260f30ae51f962(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2260f30ae51f962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2260f30ae51f962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2260F30AE51F962,
        GROUP_NAME,
        "count_rust_tm_d2260f30ae51f962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2260f30ae51f962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2260f30ae51f962)]
    fn reference_d2260f30ae51f962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2260f30ae51f962"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eed41017e7153798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EED41017E7153798,
        GROUP_NAME,
        "count_rust_pattern_eed41017e7153798"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eed41017e7153798)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eed41017e7153798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eed41017e7153798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eed41017e7153798)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eed41017e7153798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eed41017e7153798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eed41017e7153798)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eed41017e7153798)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eed41017e7153798)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eed41017e7153798)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eed41017e7153798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eed41017e7153798)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eed41017e7153798)]
    fn rust_eed41017e7153798(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eed41017e7153798"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eed41017e7153798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EED41017E7153798,
        GROUP_NAME,
        "count_rust_pattern_eed41017e7153798"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eed41017e7153798)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eed41017e7153798)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eed41017e7153798)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eed41017e7153798)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eed41017e7153798)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eed41017e7153798)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eed41017e7153798)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eed41017e7153798)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eed41017e7153798)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eed41017e7153798)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eed41017e7153798)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eed41017e7153798)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eed41017e7153798)]
    fn reference_eed41017e7153798(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eed41017e7153798"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_009ec94ba0f497db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_009EC94BA0F497DB,
        GROUP_NAME,
        "count_rust_glptt_0_9a_f_009ec94ba0f497db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_009ec94ba0f497db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_009ec94ba0f497db)]
    fn rust_009ec94ba0f497db(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_009ec94ba0f497db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_009ec94ba0f497db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_009EC94BA0F497DB,
        GROUP_NAME,
        "count_rust_glptt_0_9a_f_009ec94ba0f497db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_009ec94ba0f497db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_009ec94ba0f497db)]
    fn reference_009ec94ba0f497db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_009ec94ba0f497db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02d19e66343eb571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02D19E66343EB571,
        GROUP_NAME,
        "count_rust_glrt_0_9a_za_02d19e66343eb571"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02d19e66343eb571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02d19e66343eb571)]
    fn rust_02d19e66343eb571(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02d19e66343eb571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02d19e66343eb571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02D19E66343EB571,
        GROUP_NAME,
        "count_rust_glrt_0_9a_za_02d19e66343eb571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02d19e66343eb571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02d19e66343eb571)]
    fn reference_02d19e66343eb571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02d19e66343eb571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29a03bcae0b9b0f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29A03BCAE0B9B0F5,
        GROUP_NAME,
        "count_rust_glft_0_9a_za_29a03bcae0b9b0f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29a03bcae0b9b0f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29a03bcae0b9b0f5)]
    fn rust_29a03bcae0b9b0f5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29a03bcae0b9b0f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29a03bcae0b9b0f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29A03BCAE0B9B0F5,
        GROUP_NAME,
        "count_rust_glft_0_9a_za_29a03bcae0b9b0f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29a03bcae0b9b0f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29a03bcae0b9b0f5)]
    fn reference_29a03bcae0b9b0f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29a03bcae0b9b0f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c49dab251cb5744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C49DAB251CB5744,
        GROUP_NAME,
        "count_rust_glimt_0_9a_za_3c49dab251cb5744"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c49dab251cb5744)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c49dab251cb5744)]
    fn rust_3c49dab251cb5744(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c49dab251cb5744"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c49dab251cb5744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C49DAB251CB5744,
        GROUP_NAME,
        "count_rust_glimt_0_9a_za_3c49dab251cb5744"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c49dab251cb5744)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c49dab251cb5744)]
    fn reference_3c49dab251cb5744(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c49dab251cb5744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4abb05a5de781e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4ABB05A5DE781E46,
        GROUP_NAME,
        "count_rust_glsoat_0_9a_za_4abb05a5de781e46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4abb05a5de781e46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4abb05a5de781e46)]
    fn rust_4abb05a5de781e46(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4abb05a5de781e46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4abb05a5de781e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4ABB05A5DE781E46,
        GROUP_NAME,
        "count_rust_glsoat_0_9a_za_4abb05a5de781e46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4abb05a5de781e46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4abb05a5de781e46)]
    fn reference_4abb05a5de781e46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4abb05a5de781e46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bdcfa445ece5dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BDCFA445ECE5DD8,
        GROUP_NAME,
        "count_rust_gitlab_session_0_9a_7bdcfa445ece5dd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bdcfa445ece5dd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bdcfa445ece5dd8)]
    fn rust_7bdcfa445ece5dd8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bdcfa445ece5dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bdcfa445ece5dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDCFA445ECE5DD8,
        GROUP_NAME,
        "count_rust_gitlab_session_0_9a_7bdcfa445ece5dd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bdcfa445ece5dd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bdcfa445ece5dd8)]
    fn reference_7bdcfa445ece5dd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bdcfa445ece5dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8653ed06c988101f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8653ED06C988101F,
        GROUP_NAME,
        "count_rust_nomad_check_0_9a_8653ed06c988101f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8653ed06c988101f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8653ed06c988101f)]
    fn rust_8653ed06c988101f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8653ed06c988101f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8653ed06c988101f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8653ED06C988101F,
        GROUP_NAME,
        "count_rust_nomad_check_0_9a_8653ed06c988101f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8653ed06c988101f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8653ed06c988101f)]
    fn reference_8653ed06c988101f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8653ed06c988101f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c1cfa6626f7f364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C1CFA6626F7F364,
        GROUP_NAME,
        "count_rust_gloas_0_9a_za_8c1cfa6626f7f364"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c1cfa6626f7f364)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c1cfa6626f7f364)]
    fn rust_8c1cfa6626f7f364(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c1cfa6626f7f364"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c1cfa6626f7f364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C1CFA6626F7F364,
        GROUP_NAME,
        "count_rust_gloas_0_9a_za_8c1cfa6626f7f364"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c1cfa6626f7f364)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c1cfa6626f7f364)]
    fn reference_8c1cfa6626f7f364(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c1cfa6626f7f364"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91d19ec3686500a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91D19EC3686500A3,
        GROUP_NAME,
        "count_rust_gldt_0_9a_za_91d19ec3686500a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91d19ec3686500a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91d19ec3686500a3)]
    fn rust_91d19ec3686500a3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91d19ec3686500a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91d19ec3686500a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91D19EC3686500A3,
        GROUP_NAME,
        "count_rust_gldt_0_9a_za_91d19ec3686500a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91d19ec3686500a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91d19ec3686500a3)]
    fn reference_91d19ec3686500a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91d19ec3686500a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95332d3451bbfc86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95332D3451BBFC86,
        GROUP_NAME,
        "count_rust_glffct_0_9a_za_95332d3451bbfc86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95332d3451bbfc86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95332d3451bbfc86)]
    fn rust_95332d3451bbfc86(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95332d3451bbfc86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95332d3451bbfc86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95332D3451BBFC86,
        GROUP_NAME,
        "count_rust_glffct_0_9a_za_95332d3451bbfc86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95332d3451bbfc86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95332d3451bbfc86)]
    fn reference_95332d3451bbfc86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95332d3451bbfc86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9df5b3ff6b0d7be5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DF5B3FF6B0D7BE5,
        GROUP_NAME,
        "count_rust_glagent_0_9a_za_9df5b3ff6b0d7be5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9df5b3ff6b0d7be5)]
    fn rust_9df5b3ff6b0d7be5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9df5b3ff6b0d7be5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9df5b3ff6b0d7be5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DF5B3FF6B0D7BE5,
        GROUP_NAME,
        "count_rust_glagent_0_9a_za_9df5b3ff6b0d7be5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9df5b3ff6b0d7be5)]
    fn reference_9df5b3ff6b0d7be5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9df5b3ff6b0d7be5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4db772c0a8da903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4DB772C0A8DA903,
        GROUP_NAME,
        "count_rust_glcbt_0_9a_za_e4db772c0a8da903"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4db772c0a8da903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4db772c0a8da903)]
    fn rust_e4db772c0a8da903(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4db772c0a8da903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4db772c0a8da903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4DB772C0A8DA903,
        GROUP_NAME,
        "count_rust_glcbt_0_9a_za_e4db772c0a8da903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4db772c0a8da903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4db772c0a8da903)]
    fn reference_e4db772c0a8da903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4db772c0a8da903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98d7f43ede86b954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98D7F43EDE86B954,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_98d7f43ede86b954"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98d7f43ede86b954)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98d7f43ede86b954)]
    fn rust_98d7f43ede86b954(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98d7f43ede86b954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98d7f43ede86b954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98D7F43EDE86B954,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_98d7f43ede86b954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98d7f43ede86b954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98d7f43ede86b954)]
    fn reference_98d7f43ede86b954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98d7f43ede86b954"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3dfe46d412f0e7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3DFE46D412F0E7A,
        GROUP_NAME,
        "count_rust_0_0_9a_fx_f3dfe46d412f0e7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3dfe46d412f0e7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3dfe46d412f0e7a)]
    fn rust_f3dfe46d412f0e7a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3dfe46d412f0e7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3dfe46d412f0e7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3DFE46D412F0E7A,
        GROUP_NAME,
        "count_rust_0_0_9a_fx_f3dfe46d412f0e7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3dfe46d412f0e7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3dfe46d412f0e7a)]
    fn reference_f3dfe46d412f0e7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3dfe46d412f0e7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49f157c56143e676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49F157C56143E676,
        GROUP_NAME,
        "count_rust_a_za_z_a_49f157c56143e676"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49f157c56143e676)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49f157c56143e676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49f157c56143e676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49f157c56143e676)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49f157c56143e676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49f157c56143e676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49f157c56143e676)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49f157c56143e676)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49f157c56143e676)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49f157c56143e676)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49f157c56143e676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49f157c56143e676)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49f157c56143e676)]
    fn rust_49f157c56143e676(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49f157c56143e676"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49f157c56143e676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49F157C56143E676,
        GROUP_NAME,
        "count_rust_a_za_z_a_49f157c56143e676"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49f157c56143e676)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49f157c56143e676)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49f157c56143e676)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49f157c56143e676)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49f157c56143e676)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49f157c56143e676)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49f157c56143e676)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49f157c56143e676)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49f157c56143e676)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49f157c56143e676)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49f157c56143e676)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49f157c56143e676)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49f157c56143e676)]
    fn reference_49f157c56143e676(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49f157c56143e676"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00647b4370d1aadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00647B4370D1AADB,
        GROUP_NAME,
        "count_rust_v2_sql_00647b4370d1aadb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00647b4370d1aadb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00647b4370d1aadb)]
    fn rust_00647b4370d1aadb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00647b4370d1aadb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00647b4370d1aadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00647B4370D1AADB,
        GROUP_NAME,
        "count_rust_v2_sql_00647b4370d1aadb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00647b4370d1aadb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00647b4370d1aadb)]
    fn reference_00647b4370d1aadb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00647b4370d1aadb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0229fe64f6b6cdeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0229FE64F6B6CDEB,
        GROUP_NAME,
        "count_rust_pattern_0229fe64f6b6cdeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0229fe64f6b6cdeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0229fe64f6b6cdeb)]
    fn rust_0229fe64f6b6cdeb(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0229fe64f6b6cdeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0229fe64f6b6cdeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0229FE64F6B6CDEB,
        GROUP_NAME,
        "count_rust_pattern_0229fe64f6b6cdeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0229fe64f6b6cdeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0229fe64f6b6cdeb)]
    fn reference_0229fe64f6b6cdeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0229fe64f6b6cdeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c47b58c55e476e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C47B58C55E476E7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c47b58c55e476e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c47b58c55e476e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c47b58c55e476e7)]
    fn rust_4c47b58c55e476e7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c47b58c55e476e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c47b58c55e476e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C47B58C55E476E7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c47b58c55e476e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c47b58c55e476e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c47b58c55e476e7)]
    fn reference_4c47b58c55e476e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c47b58c55e476e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8546fd540db8d9bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8546FD540DB8D9BB,
        GROUP_NAME,
        "count_rust_pattern_8546fd540db8d9bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8546fd540db8d9bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8546fd540db8d9bb)]
    fn rust_8546fd540db8d9bb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8546fd540db8d9bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8546fd540db8d9bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8546FD540DB8D9BB,
        GROUP_NAME,
        "count_rust_pattern_8546fd540db8d9bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8546fd540db8d9bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8546fd540db8d9bb)]
    fn reference_8546fd540db8d9bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8546fd540db8d9bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_928c8009f39beb49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_928C8009F39BEB49, GROUP_NAME, "count_rust_cntrl_928c8009f39beb49")]
    #[bench::empty(args = (0usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_928c8009f39beb49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_928c8009f39beb49)]
    fn rust_928c8009f39beb49(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_928c8009f39beb49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_928c8009f39beb49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_928C8009F39BEB49,
        GROUP_NAME,
        "count_rust_cntrl_928c8009f39beb49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_928c8009f39beb49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_928c8009f39beb49)]
    fn reference_928c8009f39beb49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_928c8009f39beb49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94d1afaa35e857c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94D1AFAA35E857C8,
        GROUP_NAME,
        "count_rust_pattern_94d1afaa35e857c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94d1afaa35e857c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94d1afaa35e857c8)]
    fn rust_94d1afaa35e857c8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94d1afaa35e857c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94d1afaa35e857c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94D1AFAA35E857C8,
        GROUP_NAME,
        "count_rust_pattern_94d1afaa35e857c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94d1afaa35e857c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94d1afaa35e857c8)]
    fn reference_94d1afaa35e857c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94d1afaa35e857c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_993b52054ea0f8d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_993B52054EA0F8D4, GROUP_NAME, "count_rust_0_9_993b52054ea0f8d4")]
    #[bench::empty(args = (0usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_993b52054ea0f8d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_993b52054ea0f8d4)]
    fn rust_993b52054ea0f8d4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_993b52054ea0f8d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_993b52054ea0f8d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_993B52054EA0F8D4,
        GROUP_NAME,
        "count_rust_0_9_993b52054ea0f8d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_993b52054ea0f8d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_993b52054ea0f8d4)]
    fn reference_993b52054ea0f8d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_993b52054ea0f8d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a006cf892c05202c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A006CF892C05202C,
        GROUP_NAME,
        "count_rust_pattern_a006cf892c05202c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a006cf892c05202c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a006cf892c05202c)]
    fn rust_a006cf892c05202c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a006cf892c05202c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a006cf892c05202c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A006CF892C05202C,
        GROUP_NAME,
        "count_rust_pattern_a006cf892c05202c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a006cf892c05202c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a006cf892c05202c)]
    fn reference_a006cf892c05202c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a006cf892c05202c"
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
                criterion::BenchmarkId::new(RUST_E81E45100CB579A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e81e45100cb579a9(regime);
                    bencher.iter(|| rust_e81e45100cb579a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E81E45100CB579A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e81e45100cb579a9(regime);
                    bencher.iter(|| reference_e81e45100cb579a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F314546BA19FBB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f314546ba19fbb3(regime);
                    bencher.iter(|| rust_3f314546ba19fbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F314546BA19FBB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f314546ba19fbb3(regime);
                    bencher.iter(|| reference_3f314546ba19fbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48EC4CC7CE5F2BE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48ec4cc7ce5f2be2(regime);
                    bencher.iter(|| rust_48ec4cc7ce5f2be2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48EC4CC7CE5F2BE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48ec4cc7ce5f2be2(regime);
                    bencher.iter(|| reference_48ec4cc7ce5f2be2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1F5BF52A7B54BDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1f5bf52a7b54bde(regime);
                    bencher.iter(|| rust_a1f5bf52a7b54bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1F5BF52A7B54BDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1f5bf52a7b54bde(regime);
                    bencher.iter(|| reference_a1f5bf52a7b54bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FCFD2CA90667B22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fcfd2ca90667b22(regime);
                    bencher.iter(|| rust_3fcfd2ca90667b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FCFD2CA90667B22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fcfd2ca90667b22(regime);
                    bencher.iter(|| reference_3fcfd2ca90667b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44131DB76B5D86EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44131db76b5d86ea(regime);
                    bencher.iter(|| rust_44131db76b5d86ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44131DB76B5D86EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44131db76b5d86ea(regime);
                    bencher.iter(|| reference_44131db76b5d86ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C55AD9595D6AB6B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c55ad9595d6ab6b3(regime);
                    bencher.iter(|| rust_c55ad9595d6ab6b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C55AD9595D6AB6B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c55ad9595d6ab6b3(regime);
                    bencher.iter(|| reference_c55ad9595d6ab6b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2260F30AE51F962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2260f30ae51f962(regime);
                    bencher.iter(|| rust_d2260f30ae51f962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2260F30AE51F962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2260f30ae51f962(regime);
                    bencher.iter(|| reference_d2260f30ae51f962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EED41017E7153798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eed41017e7153798(regime);
                    bencher.iter(|| rust_eed41017e7153798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EED41017E7153798.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eed41017e7153798(regime);
                    bencher.iter(|| reference_eed41017e7153798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_009EC94BA0F497DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_009ec94ba0f497db(regime);
                    bencher.iter(|| rust_009ec94ba0f497db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_009EC94BA0F497DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_009ec94ba0f497db(regime);
                    bencher.iter(|| reference_009ec94ba0f497db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02D19E66343EB571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02d19e66343eb571(regime);
                    bencher.iter(|| rust_02d19e66343eb571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02D19E66343EB571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02d19e66343eb571(regime);
                    bencher.iter(|| reference_02d19e66343eb571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29A03BCAE0B9B0F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29a03bcae0b9b0f5(regime);
                    bencher.iter(|| rust_29a03bcae0b9b0f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29A03BCAE0B9B0F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29a03bcae0b9b0f5(regime);
                    bencher.iter(|| reference_29a03bcae0b9b0f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C49DAB251CB5744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c49dab251cb5744(regime);
                    bencher.iter(|| rust_3c49dab251cb5744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C49DAB251CB5744.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c49dab251cb5744(regime);
                    bencher.iter(|| reference_3c49dab251cb5744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4ABB05A5DE781E46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4abb05a5de781e46(regime);
                    bencher.iter(|| rust_4abb05a5de781e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4ABB05A5DE781E46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4abb05a5de781e46(regime);
                    bencher.iter(|| reference_4abb05a5de781e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BDCFA445ECE5DD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bdcfa445ece5dd8(regime);
                    bencher.iter(|| rust_7bdcfa445ece5dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDCFA445ECE5DD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bdcfa445ece5dd8(regime);
                    bencher.iter(|| reference_7bdcfa445ece5dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8653ED06C988101F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8653ed06c988101f(regime);
                    bencher.iter(|| rust_8653ed06c988101f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8653ED06C988101F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8653ed06c988101f(regime);
                    bencher.iter(|| reference_8653ed06c988101f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C1CFA6626F7F364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c1cfa6626f7f364(regime);
                    bencher.iter(|| rust_8c1cfa6626f7f364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C1CFA6626F7F364.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c1cfa6626f7f364(regime);
                    bencher.iter(|| reference_8c1cfa6626f7f364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91D19EC3686500A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91d19ec3686500a3(regime);
                    bencher.iter(|| rust_91d19ec3686500a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91D19EC3686500A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91d19ec3686500a3(regime);
                    bencher.iter(|| reference_91d19ec3686500a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95332D3451BBFC86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95332d3451bbfc86(regime);
                    bencher.iter(|| rust_95332d3451bbfc86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95332D3451BBFC86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95332d3451bbfc86(regime);
                    bencher.iter(|| reference_95332d3451bbfc86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DF5B3FF6B0D7BE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9df5b3ff6b0d7be5(regime);
                    bencher.iter(|| rust_9df5b3ff6b0d7be5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DF5B3FF6B0D7BE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9df5b3ff6b0d7be5(regime);
                    bencher.iter(|| reference_9df5b3ff6b0d7be5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4DB772C0A8DA903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4db772c0a8da903(regime);
                    bencher.iter(|| rust_e4db772c0a8da903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4DB772C0A8DA903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4db772c0a8da903(regime);
                    bencher.iter(|| reference_e4db772c0a8da903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98D7F43EDE86B954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98d7f43ede86b954(regime);
                    bencher.iter(|| rust_98d7f43ede86b954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98D7F43EDE86B954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98d7f43ede86b954(regime);
                    bencher.iter(|| reference_98d7f43ede86b954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3DFE46D412F0E7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3dfe46d412f0e7a(regime);
                    bencher.iter(|| rust_f3dfe46d412f0e7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3DFE46D412F0E7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3dfe46d412f0e7a(regime);
                    bencher.iter(|| reference_f3dfe46d412f0e7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49F157C56143E676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49f157c56143e676(regime);
                    bencher.iter(|| rust_49f157c56143e676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49F157C56143E676.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49f157c56143e676(regime);
                    bencher.iter(|| reference_49f157c56143e676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00647B4370D1AADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00647b4370d1aadb(regime);
                    bencher.iter(|| rust_00647b4370d1aadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00647B4370D1AADB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00647b4370d1aadb(regime);
                    bencher.iter(|| reference_00647b4370d1aadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0229FE64F6B6CDEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0229fe64f6b6cdeb(regime);
                    bencher.iter(|| rust_0229fe64f6b6cdeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0229FE64F6B6CDEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0229fe64f6b6cdeb(regime);
                    bencher.iter(|| reference_0229fe64f6b6cdeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C47B58C55E476E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c47b58c55e476e7(regime);
                    bencher.iter(|| rust_4c47b58c55e476e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C47B58C55E476E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c47b58c55e476e7(regime);
                    bencher.iter(|| reference_4c47b58c55e476e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8546FD540DB8D9BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8546fd540db8d9bb(regime);
                    bencher.iter(|| rust_8546fd540db8d9bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8546FD540DB8D9BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8546fd540db8d9bb(regime);
                    bencher.iter(|| reference_8546fd540db8d9bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_928C8009F39BEB49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_928c8009f39beb49(regime);
                    bencher.iter(|| rust_928c8009f39beb49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_928C8009F39BEB49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_928c8009f39beb49(regime);
                    bencher.iter(|| reference_928c8009f39beb49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94D1AFAA35E857C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94d1afaa35e857c8(regime);
                    bencher.iter(|| rust_94d1afaa35e857c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94D1AFAA35E857C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94d1afaa35e857c8(regime);
                    bencher.iter(|| reference_94d1afaa35e857c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_993B52054EA0F8D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_993b52054ea0f8d4(regime);
                    bencher.iter(|| rust_993b52054ea0f8d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_993B52054EA0F8D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_993b52054ea0f8d4(regime);
                    bencher.iter(|| reference_993b52054ea0f8d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A006CF892C05202C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a006cf892c05202c(regime);
                    bencher.iter(|| rust_a006cf892c05202c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A006CF892C05202C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a006cf892c05202c(regime);
                    bencher.iter(|| reference_a006cf892c05202c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E81E45100CB579A9 , REFERENCE_E81E45100CB579A9 , RUST_3F314546BA19FBB3 , REFERENCE_3F314546BA19FBB3 , RUST_48EC4CC7CE5F2BE2 , REFERENCE_48EC4CC7CE5F2BE2 , RUST_A1F5BF52A7B54BDE , REFERENCE_A1F5BF52A7B54BDE , RUST_3FCFD2CA90667B22 , REFERENCE_3FCFD2CA90667B22 , RUST_44131DB76B5D86EA , REFERENCE_44131DB76B5D86EA , RUST_C55AD9595D6AB6B3 , REFERENCE_C55AD9595D6AB6B3 , RUST_D2260F30AE51F962 , REFERENCE_D2260F30AE51F962 , RUST_EED41017E7153798 , REFERENCE_EED41017E7153798 , RUST_009EC94BA0F497DB , REFERENCE_009EC94BA0F497DB , RUST_02D19E66343EB571 , REFERENCE_02D19E66343EB571 , RUST_29A03BCAE0B9B0F5 , REFERENCE_29A03BCAE0B9B0F5 , RUST_3C49DAB251CB5744 , REFERENCE_3C49DAB251CB5744 , RUST_4ABB05A5DE781E46 , REFERENCE_4ABB05A5DE781E46 , RUST_7BDCFA445ECE5DD8 , REFERENCE_7BDCFA445ECE5DD8 , RUST_8653ED06C988101F , REFERENCE_8653ED06C988101F , RUST_8C1CFA6626F7F364 , REFERENCE_8C1CFA6626F7F364 , RUST_91D19EC3686500A3 , REFERENCE_91D19EC3686500A3 , RUST_95332D3451BBFC86 , REFERENCE_95332D3451BBFC86 , RUST_9DF5B3FF6B0D7BE5 , REFERENCE_9DF5B3FF6B0D7BE5 , RUST_E4DB772C0A8DA903 , REFERENCE_E4DB772C0A8DA903 , RUST_98D7F43EDE86B954 , REFERENCE_98D7F43EDE86B954 , RUST_F3DFE46D412F0E7A , REFERENCE_F3DFE46D412F0E7A , RUST_49F157C56143E676 , REFERENCE_49F157C56143E676 , RUST_00647B4370D1AADB , REFERENCE_00647B4370D1AADB , RUST_0229FE64F6B6CDEB , REFERENCE_0229FE64F6B6CDEB , RUST_4C47B58C55E476E7 , REFERENCE_4C47B58C55E476E7 , RUST_8546FD540DB8D9BB , REFERENCE_8546FD540DB8D9BB , RUST_928C8009F39BEB49 , REFERENCE_928C8009F39BEB49 , RUST_94D1AFAA35E857C8 , REFERENCE_94D1AFAA35E857C8 , RUST_993B52054EA0F8D4 , REFERENCE_993B52054EA0F8D4 , RUST_A006CF892C05202C , REFERENCE_A006CF892C05202C] , } , } ,);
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
