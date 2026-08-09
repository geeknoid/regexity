//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_012";
regexity::regex!(Native0, "\"Bytes\\s*\\(Read\\)\"=(\\d+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\"Bytes\\s*\\(Read\\)\"=(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\"Bytes\\s*\\(Write\\)\"=(\\d+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\"Bytes\\s*\\(Write\\)\"=(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[[^\\]]*\\]\\(([^)]+)\\)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[[^\\]]*\\]\\(([^)]+)\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\{\\{\\s*'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\{\\{\\s*'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "Output written on .* \\((\\d+) pages?",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "Output written on .* \\((\\d+) pages?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "id=\"revisionText\" [^>]*>([^<]*)", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "id=\"revisionText\" [^>]*>([^<]*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "id=\"titleText\" [^>]*>([^<]*)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "id=\"titleText\" [^>]*>([^<]*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "id=\"leftText\" [^>]*>([^<]*)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "id=\"leftText\" [^>]*>([^<]*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "id=\"rightText\" [^>]*>([^<]*)", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "id=\"rightText\" [^>]*>([^<]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\* '(?:.*)' (.*): (\\w+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\* '(?:.*)' (.*): (\\w+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "BUILTIN_TIME_ZONE_LIST\\s*\\[", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "BUILTIN_TIME_ZONE_LIST\\s*\\[", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\"/p\",\\s*requireAdmin\\(", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\"/p\",\\s*requireAdmin\\(", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "Promise\\.all\\(\\s*entries\\.map\\(",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "Promise\\.all\\(\\s*entries\\.map\\(",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\(\\?\\!.*\\)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\(\\?\\!.*\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "int.*5", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "int.*5", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "tx\\.Rollback\\(\\s*\\)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "tx\\.Rollback\\(\\s*\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "tx\\.Commit\\(\\s*\\)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "tx\\.Commit\\(\\s*\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "= V\\{[^}]*\\}\\(d\\)", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "= V\\{[^}]*\\}\\(d\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "map\\[.*\\]", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "map\\[.*\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\"token\": \".*\"", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\"token\": \".*\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\"accessToken\": \".*\"", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\"accessToken\": \".*\"", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\"[^\"]*\"", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\"[^\"]*\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\/.*-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\/.*-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?is)\\[\\s*\\{.*?\\}\\s*\\]", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?is)\\[\\s*\\{.*?\\}\\s*\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "<!--\\s*dws-intent:\\s*([a-z0-9][a-z0-9._-]*)\\s*-->",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "<!--\\s*dws-intent:\\s*([a-z0-9][a-z0-9._-]*)\\s*-->",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.name\\s*=\\s*(?P<name>\\S+)", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.name\\s*=\\s*(?P<name>\\S+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\"In use vid memory\"\\s*=\\s*(\\d+)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\"In use vid memory\"\\s*=\\s*(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "DefaultAdmitProm\\s*=\\s*(\\d+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "DefaultAdmitProm\\s*=\\s*(\\d+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "source\\s*=\\s*(\\S+)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "source\\s*=\\s*(\\S+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\.version\\s*=\\s*(?P<version>\\S+)",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\.version\\s*=\\s*(?P<version>\\S+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\.license\\s*=\\s*(?P<license>\\S+)",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\.license\\s*=\\s*(?P<license>\\S+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\"In use system memory\"\\s*=\\s*(\\d+)",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\"In use system memory\"\\s*=\\s*(\\d+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16326usize,
        id: "7873638d0be48b15",
        pattern: "\"Bytes\\s*\\(Read\\)\"=(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1367",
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
        index: 16327usize,
        id: "a22eed1a1a67b302",
        pattern: "\"Bytes\\s*\\(Write\\)\"=(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1368",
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
        index: 15614usize,
        id: "efb827d554ba3f6a",
        pattern: "\\[[^\\]]*\\]\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L13",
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
        index: 8528usize,
        id: "f76cd79beaa401e6",
        pattern: "\\{\\{\\s*'([^']+)'\\s+\\|\\s+translate\\s*\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
        index: 16648usize,
        id: "5314a95c06428435",
        pattern: "Output written on .* \\((\\d+) pages?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L158",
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
        index: 13449usize,
        id: "626fc2bbf26c1816",
        pattern: "id=\"revisionText\" [^>]*>([^<]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 13452usize,
        id: "67271c139fdd626d",
        pattern: "id=\"titleText\" [^>]*>([^<]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 13447usize,
        id: "ca947a8eb3d51e2e",
        pattern: "id=\"leftText\" [^>]*>([^<]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 13451usize,
        id: "cf6c3a705e165179",
        pattern: "id=\"rightText\" [^>]*>([^<]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 15776usize,
        id: "a5bef073a8b5a451",
        pattern: "\\* '(?:.*)' (.*): (\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/check/definition.go#L305",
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
        index: 15784usize,
        id: "0014514a76793e0c",
        pattern: "BUILTIN_TIME_ZONE_LIST\\s*\\[",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nakagami/firebirdsql/blob/525d187b86865f0d07548c26c7e71131802c134e/_attic/timezonemap/main.go#L55",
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
        index: 16083usize,
        id: "0ecd90070f8818b3",
        pattern: "\"/p\",\\s*requireAdmin\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gaboracnicolai/talyvor-lens/blob/074c13ab73bc6b9142d91174d512a97c0ae5f602/cmd/lens/route_registration_scan_table_test.go#L248",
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
        index: 15975usize,
        id: "323e9b5420d0a7d4",
        pattern: "Promise\\.all\\(\\s*entries\\.map\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L123",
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
        index: 6528usize,
        id: "33afc91093eedb34",
        pattern: "\\(\\?\\!.*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/misconf/config_schema.go",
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
        index: 16073usize,
        id: "45c5186e2bd1dce1",
        pattern: "int.*5",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akenejie/tunnneji-tail/blob/b1fbbb4b4e01311f17193855d9776968332c0bb8/util/ctxkey/key_test.go#L102",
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
        index: 16381usize,
        id: "53cd6980b159ae57",
        pattern: "tx\\.Rollback\\(\\s*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LeGeRyChEeSe/vrhub-server/blob/abc5e368deea981da049c1e322aaef3d300a4bbc/internal/api/setup_test.go#L1772",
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
        index: 16380usize,
        id: "645785156fdd8578",
        pattern: "tx\\.Commit\\(\\s*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LeGeRyChEeSe/vrhub-server/blob/abc5e368deea981da049c1e322aaef3d300a4bbc/internal/api/setup_test.go#L1767",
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
        index: 15736usize,
        id: "7af3fa1bf741a93c",
        pattern: "= V\\{[^}]*\\}\\(d\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/arm64/instruction.go#L19",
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
        index: 13535usize,
        id: "9d3f66a148e5c8a7",
        pattern: "map\\[.*\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/gitops-engine/pkg/utils/kube/kube.go",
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
        index: 16414usize,
        id: "d56293ba8d57301e",
        pattern: "\"token\": \".*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L37",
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
        index: 16415usize,
        id: "f388bef569c62008",
        pattern: "\"accessToken\": \".*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L41",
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
        index: 282usize,
        id: "ff7381f13fdd5bbd",
        pattern: "\"[^\"]*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/csv/csv.go",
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
        index: 6811usize,
        id: "c5b2e38a9a9b1614",
        pattern: "\\/.*-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/drivers/docker/reconcile_dangling.go",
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
        index: 16214usize,
        id: "3a4400f8379a6aae",
        pattern: "(?is)\\[\\s*\\{.*?\\}\\s*\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L22",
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
        index: 15787usize,
        id: "fcab3517cfd75db7",
        pattern: "<!--\\s*dws-intent:\\s*([a-z0-9][a-z0-9._-]*)\\s*-->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DingTalk-Real-AI/dingtalk-workspace-cli/blob/838fde72fcc2f7ac9f5258f5fd42eae8b998571d/scripts/policy/multi-doc-skill-chain/main.go#L36",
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
        index: 6756usize,
        id: "140078e62e8ef39a",
        pattern: "\\.name\\s*=\\s*(?P<name>\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/ruby/gemspec/parse.go",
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
        index: 16034usize,
        id: "450cea73990cfc7a",
        pattern: "\"In use vid memory\"\\s*=\\s*(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/OpenCSGs/csglite/blob/acbdf209edca1c6eb3b5fd79a28f95c75772be44/internal/server/handlers_system.go#L825",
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
        index: 15972usize,
        id: "6210801fd0fdf2be",
        pattern: "DefaultAdmitProm\\s*=\\s*(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L81",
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
        index: 16004usize,
        id: "75facc7bf9e1e70a",
        pattern: "source\\s*=\\s*(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/generator/dsl_convert.go#L15",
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
        index: 6779usize,
        id: "ab0e42d571623914",
        pattern: "\\.version\\s*=\\s*(?P<version>\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/ruby/gemspec/parse.go",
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
        index: 6741usize,
        id: "b27958706b83993c",
        pattern: "\\.license\\s*=\\s*(?P<license>\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/ruby/gemspec/parse.go",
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
        index: 16032usize,
        id: "ed391aa63fd42062",
        pattern: "\"In use system memory\"\\s*=\\s*(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/OpenCSGs/csglite/blob/acbdf209edca1c6eb3b5fd79a28f95c75772be44/internal/server/handlers_system.go#L823",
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
    fn setup_rust_7873638d0be48b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7873638D0BE48B15,
        GROUP_NAME,
        "count_rust_bytes_s_read_d_7873638d0be48b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7873638d0be48b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7873638d0be48b15)]
    fn rust_7873638d0be48b15(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7873638d0be48b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7873638d0be48b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7873638D0BE48B15,
        GROUP_NAME,
        "count_rust_bytes_s_read_d_7873638d0be48b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7873638d0be48b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7873638d0be48b15)]
    fn reference_7873638d0be48b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7873638d0be48b15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a22eed1a1a67b302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A22EED1A1A67B302,
        GROUP_NAME,
        "count_rust_bytes_s_write_d_a22eed1a1a67b302"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a22eed1a1a67b302)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a22eed1a1a67b302)]
    fn rust_a22eed1a1a67b302(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a22eed1a1a67b302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a22eed1a1a67b302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A22EED1A1A67B302,
        GROUP_NAME,
        "count_rust_bytes_s_write_d_a22eed1a1a67b302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a22eed1a1a67b302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a22eed1a1a67b302)]
    fn reference_a22eed1a1a67b302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a22eed1a1a67b302"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb827d554ba3f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB827D554BA3F6A,
        GROUP_NAME,
        "count_rust_pattern_efb827d554ba3f6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb827d554ba3f6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb827d554ba3f6a)]
    fn rust_efb827d554ba3f6a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb827d554ba3f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb827d554ba3f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB827D554BA3F6A,
        GROUP_NAME,
        "count_rust_pattern_efb827d554ba3f6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb827d554ba3f6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb827d554ba3f6a)]
    fn reference_efb827d554ba3f6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb827d554ba3f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f76cd79beaa401e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F76CD79BEAA401E6,
        GROUP_NAME,
        "count_rust_s_s_s_translate_f76cd79beaa401e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f76cd79beaa401e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f76cd79beaa401e6)]
    fn rust_f76cd79beaa401e6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f76cd79beaa401e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f76cd79beaa401e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F76CD79BEAA401E6,
        GROUP_NAME,
        "count_rust_s_s_s_translate_f76cd79beaa401e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f76cd79beaa401e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f76cd79beaa401e6)]
    fn reference_f76cd79beaa401e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f76cd79beaa401e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5314a95c06428435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5314A95C06428435,
        GROUP_NAME,
        "count_rust_output_written_on_d_5314a95c06428435"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5314a95c06428435)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5314a95c06428435)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5314a95c06428435)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5314a95c06428435)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5314a95c06428435)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5314a95c06428435)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5314a95c06428435)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5314a95c06428435)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5314a95c06428435)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5314a95c06428435)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5314a95c06428435)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5314a95c06428435)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5314a95c06428435)]
    fn rust_5314a95c06428435(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5314a95c06428435"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5314a95c06428435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5314A95C06428435,
        GROUP_NAME,
        "count_rust_output_written_on_d_5314a95c06428435"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5314a95c06428435)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5314a95c06428435)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5314a95c06428435)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5314a95c06428435)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5314a95c06428435)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5314a95c06428435)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5314a95c06428435)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5314a95c06428435)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5314a95c06428435)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5314a95c06428435)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5314a95c06428435)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5314a95c06428435)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5314a95c06428435)]
    fn reference_5314a95c06428435(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5314a95c06428435"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_626fc2bbf26c1816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_626FC2BBF26C1816,
        GROUP_NAME,
        "count_rust_id_revisiontext_626fc2bbf26c1816"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::space_run(args = (8usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::alternating(args = (10usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_626fc2bbf26c1816)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_626fc2bbf26c1816)]
    fn rust_626fc2bbf26c1816(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_626fc2bbf26c1816"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_626fc2bbf26c1816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_626FC2BBF26C1816,
        GROUP_NAME,
        "count_rust_id_revisiontext_626fc2bbf26c1816"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_626fc2bbf26c1816)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_626fc2bbf26c1816)]
    fn reference_626fc2bbf26c1816(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_626fc2bbf26c1816"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67271c139fdd626d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67271C139FDD626D,
        GROUP_NAME,
        "count_rust_id_titletext_67271c139fdd626d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67271c139fdd626d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67271c139fdd626d)]
    fn rust_67271c139fdd626d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67271c139fdd626d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67271c139fdd626d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67271C139FDD626D,
        GROUP_NAME,
        "count_rust_id_titletext_67271c139fdd626d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67271c139fdd626d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67271c139fdd626d)]
    fn reference_67271c139fdd626d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67271c139fdd626d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca947a8eb3d51e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA947A8EB3D51E2E,
        GROUP_NAME,
        "count_rust_id_lefttext_ca947a8eb3d51e2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca947a8eb3d51e2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca947a8eb3d51e2e)]
    fn rust_ca947a8eb3d51e2e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca947a8eb3d51e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca947a8eb3d51e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA947A8EB3D51E2E,
        GROUP_NAME,
        "count_rust_id_lefttext_ca947a8eb3d51e2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca947a8eb3d51e2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca947a8eb3d51e2e)]
    fn reference_ca947a8eb3d51e2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca947a8eb3d51e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf6c3a705e165179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF6C3A705E165179,
        GROUP_NAME,
        "count_rust_id_righttext_cf6c3a705e165179"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf6c3a705e165179)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf6c3a705e165179)]
    fn rust_cf6c3a705e165179(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf6c3a705e165179"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf6c3a705e165179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF6C3A705E165179,
        GROUP_NAME,
        "count_rust_id_righttext_cf6c3a705e165179"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf6c3a705e165179)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf6c3a705e165179)]
    fn reference_cf6c3a705e165179(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf6c3a705e165179"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5bef073a8b5a451(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5BEF073A8B5A451, GROUP_NAME, "count_rust_w_a5bef073a8b5a451")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5bef073a8b5a451)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5bef073a8b5a451)]
    fn rust_a5bef073a8b5a451(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5bef073a8b5a451"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5bef073a8b5a451(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5BEF073A8B5A451,
        GROUP_NAME,
        "count_rust_w_a5bef073a8b5a451"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5bef073a8b5a451)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5bef073a8b5a451)]
    fn reference_a5bef073a8b5a451(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5bef073a8b5a451"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0014514a76793e0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0014514A76793E0C,
        GROUP_NAME,
        "count_rust_builtin_time_zone_list_0014514a76793e0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0014514a76793e0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0014514a76793e0c)]
    fn rust_0014514a76793e0c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0014514a76793e0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0014514a76793e0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0014514A76793E0C,
        GROUP_NAME,
        "count_rust_builtin_time_zone_list_0014514a76793e0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0014514a76793e0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0014514a76793e0c)]
    fn reference_0014514a76793e0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0014514a76793e0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ecd90070f8818b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ECD90070F8818B3,
        GROUP_NAME,
        "count_rust_p_s_requireadmin_0ecd90070f8818b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ecd90070f8818b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ecd90070f8818b3)]
    fn rust_0ecd90070f8818b3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ecd90070f8818b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ecd90070f8818b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ECD90070F8818B3,
        GROUP_NAME,
        "count_rust_p_s_requireadmin_0ecd90070f8818b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ecd90070f8818b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ecd90070f8818b3)]
    fn reference_0ecd90070f8818b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ecd90070f8818b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_323e9b5420d0a7d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_323E9B5420D0A7D4,
        GROUP_NAME,
        "count_rust_promise_all_s_entries_323e9b5420d0a7d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_323e9b5420d0a7d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_323e9b5420d0a7d4)]
    fn rust_323e9b5420d0a7d4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_323e9b5420d0a7d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_323e9b5420d0a7d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_323E9B5420D0A7D4,
        GROUP_NAME,
        "count_rust_promise_all_s_entries_323e9b5420d0a7d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_323e9b5420d0a7d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_323e9b5420d0a7d4)]
    fn reference_323e9b5420d0a7d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_323e9b5420d0a7d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33afc91093eedb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33AFC91093EEDB34,
        GROUP_NAME,
        "count_rust_pattern_33afc91093eedb34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33afc91093eedb34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33afc91093eedb34)]
    fn rust_33afc91093eedb34(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33afc91093eedb34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33afc91093eedb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33AFC91093EEDB34,
        GROUP_NAME,
        "count_rust_pattern_33afc91093eedb34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33afc91093eedb34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33afc91093eedb34)]
    fn reference_33afc91093eedb34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33afc91093eedb34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45c5186e2bd1dce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_45C5186E2BD1DCE1, GROUP_NAME, "count_rust_int_5_45c5186e2bd1dce1")]
    #[bench::empty(args = (0usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45c5186e2bd1dce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45c5186e2bd1dce1)]
    fn rust_45c5186e2bd1dce1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45c5186e2bd1dce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45c5186e2bd1dce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45C5186E2BD1DCE1,
        GROUP_NAME,
        "count_rust_int_5_45c5186e2bd1dce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45c5186e2bd1dce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45c5186e2bd1dce1)]
    fn reference_45c5186e2bd1dce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45c5186e2bd1dce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53cd6980b159ae57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53CD6980B159AE57,
        GROUP_NAME,
        "count_rust_tx_rollback_s_53cd6980b159ae57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53cd6980b159ae57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53cd6980b159ae57)]
    fn rust_53cd6980b159ae57(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53cd6980b159ae57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53cd6980b159ae57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53CD6980B159AE57,
        GROUP_NAME,
        "count_rust_tx_rollback_s_53cd6980b159ae57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53cd6980b159ae57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53cd6980b159ae57)]
    fn reference_53cd6980b159ae57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53cd6980b159ae57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_645785156fdd8578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_645785156FDD8578,
        GROUP_NAME,
        "count_rust_tx_commit_s_645785156fdd8578"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_645785156fdd8578)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_645785156fdd8578)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_645785156fdd8578)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_645785156fdd8578)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_645785156fdd8578)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_645785156fdd8578)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_645785156fdd8578)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_645785156fdd8578)]
    #[bench::space_run(args = (8usize), setup = setup_rust_645785156fdd8578)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_645785156fdd8578)]
    #[bench::alternating(args = (10usize), setup = setup_rust_645785156fdd8578)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_645785156fdd8578)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_645785156fdd8578)]
    fn rust_645785156fdd8578(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_645785156fdd8578"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_645785156fdd8578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_645785156FDD8578,
        GROUP_NAME,
        "count_rust_tx_commit_s_645785156fdd8578"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_645785156fdd8578)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_645785156fdd8578)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_645785156fdd8578)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_645785156fdd8578)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_645785156fdd8578)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_645785156fdd8578)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_645785156fdd8578)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_645785156fdd8578)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_645785156fdd8578)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_645785156fdd8578)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_645785156fdd8578)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_645785156fdd8578)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_645785156fdd8578)]
    fn reference_645785156fdd8578(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_645785156fdd8578"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7af3fa1bf741a93c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7AF3FA1BF741A93C, GROUP_NAME, "count_rust_v_d_7af3fa1bf741a93c")]
    #[bench::empty(args = (0usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7af3fa1bf741a93c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7af3fa1bf741a93c)]
    fn rust_7af3fa1bf741a93c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7af3fa1bf741a93c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7af3fa1bf741a93c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AF3FA1BF741A93C,
        GROUP_NAME,
        "count_rust_v_d_7af3fa1bf741a93c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7af3fa1bf741a93c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7af3fa1bf741a93c)]
    fn reference_7af3fa1bf741a93c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7af3fa1bf741a93c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d3f66a148e5c8a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D3F66A148E5C8A7, GROUP_NAME, "count_rust_map_9d3f66a148e5c8a7")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d3f66a148e5c8a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d3f66a148e5c8a7)]
    fn rust_9d3f66a148e5c8a7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d3f66a148e5c8a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d3f66a148e5c8a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D3F66A148E5C8A7,
        GROUP_NAME,
        "count_rust_map_9d3f66a148e5c8a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d3f66a148e5c8a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d3f66a148e5c8a7)]
    fn reference_9d3f66a148e5c8a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d3f66a148e5c8a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d56293ba8d57301e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D56293BA8D57301E, GROUP_NAME, "count_rust_token_d56293ba8d57301e")]
    #[bench::empty(args = (0usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d56293ba8d57301e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d56293ba8d57301e)]
    fn rust_d56293ba8d57301e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d56293ba8d57301e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d56293ba8d57301e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D56293BA8D57301E,
        GROUP_NAME,
        "count_rust_token_d56293ba8d57301e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d56293ba8d57301e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d56293ba8d57301e)]
    fn reference_d56293ba8d57301e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d56293ba8d57301e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f388bef569c62008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F388BEF569C62008,
        GROUP_NAME,
        "count_rust_accesstoken_f388bef569c62008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f388bef569c62008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f388bef569c62008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f388bef569c62008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f388bef569c62008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f388bef569c62008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f388bef569c62008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f388bef569c62008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f388bef569c62008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f388bef569c62008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f388bef569c62008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f388bef569c62008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f388bef569c62008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f388bef569c62008)]
    fn rust_f388bef569c62008(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f388bef569c62008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f388bef569c62008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F388BEF569C62008,
        GROUP_NAME,
        "count_rust_accesstoken_f388bef569c62008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f388bef569c62008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f388bef569c62008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f388bef569c62008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f388bef569c62008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f388bef569c62008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f388bef569c62008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f388bef569c62008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f388bef569c62008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f388bef569c62008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f388bef569c62008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f388bef569c62008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f388bef569c62008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f388bef569c62008)]
    fn reference_f388bef569c62008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f388bef569c62008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff7381f13fdd5bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF7381F13FDD5BBD,
        GROUP_NAME,
        "count_rust_pattern_ff7381f13fdd5bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff7381f13fdd5bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff7381f13fdd5bbd)]
    fn rust_ff7381f13fdd5bbd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff7381f13fdd5bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff7381f13fdd5bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF7381F13FDD5BBD,
        GROUP_NAME,
        "count_rust_pattern_ff7381f13fdd5bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff7381f13fdd5bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff7381f13fdd5bbd)]
    fn reference_ff7381f13fdd5bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff7381f13fdd5bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5b2e38a9a9b1614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5B2E38A9A9B1614,
        GROUP_NAME,
        "count_rust_0_9a_f_8_c5b2e38a9a9b1614"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5b2e38a9a9b1614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5b2e38a9a9b1614)]
    fn rust_c5b2e38a9a9b1614(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5b2e38a9a9b1614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5b2e38a9a9b1614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5B2E38A9A9B1614,
        GROUP_NAME,
        "count_rust_0_9a_f_8_c5b2e38a9a9b1614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5b2e38a9a9b1614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5b2e38a9a9b1614)]
    fn reference_c5b2e38a9a9b1614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5b2e38a9a9b1614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a4400f8379a6aae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A4400F8379A6AAE,
        GROUP_NAME,
        "count_rust_is_s_s_3a4400f8379a6aae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a4400f8379a6aae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a4400f8379a6aae)]
    fn rust_3a4400f8379a6aae(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a4400f8379a6aae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a4400f8379a6aae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A4400F8379A6AAE,
        GROUP_NAME,
        "count_rust_is_s_s_3a4400f8379a6aae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a4400f8379a6aae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a4400f8379a6aae)]
    fn reference_3a4400f8379a6aae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a4400f8379a6aae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcab3517cfd75db7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCAB3517CFD75DB7,
        GROUP_NAME,
        "count_rust_s_dws_intent_s_fcab3517cfd75db7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcab3517cfd75db7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcab3517cfd75db7)]
    fn rust_fcab3517cfd75db7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcab3517cfd75db7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcab3517cfd75db7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCAB3517CFD75DB7,
        GROUP_NAME,
        "count_rust_s_dws_intent_s_fcab3517cfd75db7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcab3517cfd75db7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcab3517cfd75db7)]
    fn reference_fcab3517cfd75db7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcab3517cfd75db7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_140078e62e8ef39a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_140078E62E8EF39A,
        GROUP_NAME,
        "count_rust_name_s_s_p_140078e62e8ef39a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_140078e62e8ef39a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_140078e62e8ef39a)]
    fn rust_140078e62e8ef39a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_140078e62e8ef39a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_140078e62e8ef39a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_140078E62E8EF39A,
        GROUP_NAME,
        "count_rust_name_s_s_p_140078e62e8ef39a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_140078e62e8ef39a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_140078e62e8ef39a)]
    fn reference_140078e62e8ef39a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_140078e62e8ef39a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_450cea73990cfc7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_450CEA73990CFC7A,
        GROUP_NAME,
        "count_rust_in_use_vid_memory_450cea73990cfc7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_450cea73990cfc7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_450cea73990cfc7a)]
    fn rust_450cea73990cfc7a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_450cea73990cfc7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_450cea73990cfc7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_450CEA73990CFC7A,
        GROUP_NAME,
        "count_rust_in_use_vid_memory_450cea73990cfc7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_450cea73990cfc7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_450cea73990cfc7a)]
    fn reference_450cea73990cfc7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_450cea73990cfc7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6210801fd0fdf2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6210801FD0FDF2BE,
        GROUP_NAME,
        "count_rust_defaultadmitprom_s_s_d_6210801fd0fdf2be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6210801fd0fdf2be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6210801fd0fdf2be)]
    fn rust_6210801fd0fdf2be(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6210801fd0fdf2be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6210801fd0fdf2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6210801FD0FDF2BE,
        GROUP_NAME,
        "count_rust_defaultadmitprom_s_s_d_6210801fd0fdf2be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6210801fd0fdf2be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6210801fd0fdf2be)]
    fn reference_6210801fd0fdf2be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6210801fd0fdf2be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75facc7bf9e1e70a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75FACC7BF9E1E70A,
        GROUP_NAME,
        "count_rust_source_s_s_s_75facc7bf9e1e70a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75facc7bf9e1e70a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75facc7bf9e1e70a)]
    fn rust_75facc7bf9e1e70a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75facc7bf9e1e70a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75facc7bf9e1e70a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75FACC7BF9E1E70A,
        GROUP_NAME,
        "count_rust_source_s_s_s_75facc7bf9e1e70a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75facc7bf9e1e70a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75facc7bf9e1e70a)]
    fn reference_75facc7bf9e1e70a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75facc7bf9e1e70a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab0e42d571623914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB0E42D571623914,
        GROUP_NAME,
        "count_rust_version_s_s_p_ab0e42d571623914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab0e42d571623914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab0e42d571623914)]
    fn rust_ab0e42d571623914(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab0e42d571623914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab0e42d571623914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB0E42D571623914,
        GROUP_NAME,
        "count_rust_version_s_s_p_ab0e42d571623914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab0e42d571623914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab0e42d571623914)]
    fn reference_ab0e42d571623914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab0e42d571623914"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b27958706b83993c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B27958706B83993C,
        GROUP_NAME,
        "count_rust_license_s_s_p_b27958706b83993c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b27958706b83993c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b27958706b83993c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b27958706b83993c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b27958706b83993c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b27958706b83993c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b27958706b83993c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b27958706b83993c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b27958706b83993c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b27958706b83993c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b27958706b83993c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b27958706b83993c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b27958706b83993c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b27958706b83993c)]
    fn rust_b27958706b83993c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b27958706b83993c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b27958706b83993c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B27958706B83993C,
        GROUP_NAME,
        "count_rust_license_s_s_p_b27958706b83993c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b27958706b83993c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b27958706b83993c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b27958706b83993c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b27958706b83993c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b27958706b83993c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b27958706b83993c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b27958706b83993c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b27958706b83993c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b27958706b83993c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b27958706b83993c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b27958706b83993c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b27958706b83993c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b27958706b83993c)]
    fn reference_b27958706b83993c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b27958706b83993c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed391aa63fd42062(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED391AA63FD42062,
        GROUP_NAME,
        "count_rust_in_use_system_memory_ed391aa63fd42062"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed391aa63fd42062)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed391aa63fd42062)]
    fn rust_ed391aa63fd42062(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed391aa63fd42062"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed391aa63fd42062(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED391AA63FD42062,
        GROUP_NAME,
        "count_rust_in_use_system_memory_ed391aa63fd42062"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed391aa63fd42062)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed391aa63fd42062)]
    fn reference_ed391aa63fd42062(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed391aa63fd42062"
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
                criterion::BenchmarkId::new(RUST_7873638D0BE48B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7873638d0be48b15(regime);
                    bencher.iter(|| rust_7873638d0be48b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7873638D0BE48B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7873638d0be48b15(regime);
                    bencher.iter(|| reference_7873638d0be48b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A22EED1A1A67B302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a22eed1a1a67b302(regime);
                    bencher.iter(|| rust_a22eed1a1a67b302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A22EED1A1A67B302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a22eed1a1a67b302(regime);
                    bencher.iter(|| reference_a22eed1a1a67b302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB827D554BA3F6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb827d554ba3f6a(regime);
                    bencher.iter(|| rust_efb827d554ba3f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB827D554BA3F6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb827d554ba3f6a(regime);
                    bencher.iter(|| reference_efb827d554ba3f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F76CD79BEAA401E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f76cd79beaa401e6(regime);
                    bencher.iter(|| rust_f76cd79beaa401e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F76CD79BEAA401E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f76cd79beaa401e6(regime);
                    bencher.iter(|| reference_f76cd79beaa401e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5314A95C06428435.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5314a95c06428435(regime);
                    bencher.iter(|| rust_5314a95c06428435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5314A95C06428435.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5314a95c06428435(regime);
                    bencher.iter(|| reference_5314a95c06428435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_626FC2BBF26C1816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_626fc2bbf26c1816(regime);
                    bencher.iter(|| rust_626fc2bbf26c1816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_626FC2BBF26C1816.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_626fc2bbf26c1816(regime);
                    bencher.iter(|| reference_626fc2bbf26c1816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67271C139FDD626D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67271c139fdd626d(regime);
                    bencher.iter(|| rust_67271c139fdd626d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67271C139FDD626D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67271c139fdd626d(regime);
                    bencher.iter(|| reference_67271c139fdd626d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA947A8EB3D51E2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca947a8eb3d51e2e(regime);
                    bencher.iter(|| rust_ca947a8eb3d51e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA947A8EB3D51E2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca947a8eb3d51e2e(regime);
                    bencher.iter(|| reference_ca947a8eb3d51e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF6C3A705E165179.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf6c3a705e165179(regime);
                    bencher.iter(|| rust_cf6c3a705e165179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF6C3A705E165179.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf6c3a705e165179(regime);
                    bencher.iter(|| reference_cf6c3a705e165179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5BEF073A8B5A451.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5bef073a8b5a451(regime);
                    bencher.iter(|| rust_a5bef073a8b5a451(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5BEF073A8B5A451.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5bef073a8b5a451(regime);
                    bencher.iter(|| reference_a5bef073a8b5a451(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0014514A76793E0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0014514a76793e0c(regime);
                    bencher.iter(|| rust_0014514a76793e0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0014514A76793E0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0014514a76793e0c(regime);
                    bencher.iter(|| reference_0014514a76793e0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ECD90070F8818B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ecd90070f8818b3(regime);
                    bencher.iter(|| rust_0ecd90070f8818b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ECD90070F8818B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ecd90070f8818b3(regime);
                    bencher.iter(|| reference_0ecd90070f8818b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_323E9B5420D0A7D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_323e9b5420d0a7d4(regime);
                    bencher.iter(|| rust_323e9b5420d0a7d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_323E9B5420D0A7D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_323e9b5420d0a7d4(regime);
                    bencher.iter(|| reference_323e9b5420d0a7d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33AFC91093EEDB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33afc91093eedb34(regime);
                    bencher.iter(|| rust_33afc91093eedb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33AFC91093EEDB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33afc91093eedb34(regime);
                    bencher.iter(|| reference_33afc91093eedb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45C5186E2BD1DCE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45c5186e2bd1dce1(regime);
                    bencher.iter(|| rust_45c5186e2bd1dce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45C5186E2BD1DCE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45c5186e2bd1dce1(regime);
                    bencher.iter(|| reference_45c5186e2bd1dce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53CD6980B159AE57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53cd6980b159ae57(regime);
                    bencher.iter(|| rust_53cd6980b159ae57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53CD6980B159AE57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53cd6980b159ae57(regime);
                    bencher.iter(|| reference_53cd6980b159ae57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_645785156FDD8578.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_645785156fdd8578(regime);
                    bencher.iter(|| rust_645785156fdd8578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_645785156FDD8578.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_645785156fdd8578(regime);
                    bencher.iter(|| reference_645785156fdd8578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AF3FA1BF741A93C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7af3fa1bf741a93c(regime);
                    bencher.iter(|| rust_7af3fa1bf741a93c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AF3FA1BF741A93C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7af3fa1bf741a93c(regime);
                    bencher.iter(|| reference_7af3fa1bf741a93c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D3F66A148E5C8A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d3f66a148e5c8a7(regime);
                    bencher.iter(|| rust_9d3f66a148e5c8a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D3F66A148E5C8A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d3f66a148e5c8a7(regime);
                    bencher.iter(|| reference_9d3f66a148e5c8a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D56293BA8D57301E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d56293ba8d57301e(regime);
                    bencher.iter(|| rust_d56293ba8d57301e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D56293BA8D57301E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d56293ba8d57301e(regime);
                    bencher.iter(|| reference_d56293ba8d57301e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F388BEF569C62008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f388bef569c62008(regime);
                    bencher.iter(|| rust_f388bef569c62008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F388BEF569C62008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f388bef569c62008(regime);
                    bencher.iter(|| reference_f388bef569c62008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF7381F13FDD5BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff7381f13fdd5bbd(regime);
                    bencher.iter(|| rust_ff7381f13fdd5bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF7381F13FDD5BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff7381f13fdd5bbd(regime);
                    bencher.iter(|| reference_ff7381f13fdd5bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5B2E38A9A9B1614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5b2e38a9a9b1614(regime);
                    bencher.iter(|| rust_c5b2e38a9a9b1614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5B2E38A9A9B1614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5b2e38a9a9b1614(regime);
                    bencher.iter(|| reference_c5b2e38a9a9b1614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A4400F8379A6AAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a4400f8379a6aae(regime);
                    bencher.iter(|| rust_3a4400f8379a6aae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A4400F8379A6AAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a4400f8379a6aae(regime);
                    bencher.iter(|| reference_3a4400f8379a6aae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCAB3517CFD75DB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcab3517cfd75db7(regime);
                    bencher.iter(|| rust_fcab3517cfd75db7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCAB3517CFD75DB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcab3517cfd75db7(regime);
                    bencher.iter(|| reference_fcab3517cfd75db7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_140078E62E8EF39A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_140078e62e8ef39a(regime);
                    bencher.iter(|| rust_140078e62e8ef39a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_140078E62E8EF39A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_140078e62e8ef39a(regime);
                    bencher.iter(|| reference_140078e62e8ef39a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_450CEA73990CFC7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_450cea73990cfc7a(regime);
                    bencher.iter(|| rust_450cea73990cfc7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_450CEA73990CFC7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_450cea73990cfc7a(regime);
                    bencher.iter(|| reference_450cea73990cfc7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6210801FD0FDF2BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6210801fd0fdf2be(regime);
                    bencher.iter(|| rust_6210801fd0fdf2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6210801FD0FDF2BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6210801fd0fdf2be(regime);
                    bencher.iter(|| reference_6210801fd0fdf2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75FACC7BF9E1E70A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75facc7bf9e1e70a(regime);
                    bencher.iter(|| rust_75facc7bf9e1e70a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75FACC7BF9E1E70A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75facc7bf9e1e70a(regime);
                    bencher.iter(|| reference_75facc7bf9e1e70a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB0E42D571623914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab0e42d571623914(regime);
                    bencher.iter(|| rust_ab0e42d571623914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB0E42D571623914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab0e42d571623914(regime);
                    bencher.iter(|| reference_ab0e42d571623914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B27958706B83993C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b27958706b83993c(regime);
                    bencher.iter(|| rust_b27958706b83993c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B27958706B83993C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b27958706b83993c(regime);
                    bencher.iter(|| reference_b27958706b83993c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED391AA63FD42062.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed391aa63fd42062(regime);
                    bencher.iter(|| rust_ed391aa63fd42062(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED391AA63FD42062.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed391aa63fd42062(regime);
                    bencher.iter(|| reference_ed391aa63fd42062(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7873638D0BE48B15 , REFERENCE_7873638D0BE48B15 , RUST_A22EED1A1A67B302 , REFERENCE_A22EED1A1A67B302 , RUST_EFB827D554BA3F6A , REFERENCE_EFB827D554BA3F6A , RUST_F76CD79BEAA401E6 , REFERENCE_F76CD79BEAA401E6 , RUST_5314A95C06428435 , REFERENCE_5314A95C06428435 , RUST_626FC2BBF26C1816 , REFERENCE_626FC2BBF26C1816 , RUST_67271C139FDD626D , REFERENCE_67271C139FDD626D , RUST_CA947A8EB3D51E2E , REFERENCE_CA947A8EB3D51E2E , RUST_CF6C3A705E165179 , REFERENCE_CF6C3A705E165179 , RUST_A5BEF073A8B5A451 , REFERENCE_A5BEF073A8B5A451 , RUST_0014514A76793E0C , REFERENCE_0014514A76793E0C , RUST_0ECD90070F8818B3 , REFERENCE_0ECD90070F8818B3 , RUST_323E9B5420D0A7D4 , REFERENCE_323E9B5420D0A7D4 , RUST_33AFC91093EEDB34 , REFERENCE_33AFC91093EEDB34 , RUST_45C5186E2BD1DCE1 , REFERENCE_45C5186E2BD1DCE1 , RUST_53CD6980B159AE57 , REFERENCE_53CD6980B159AE57 , RUST_645785156FDD8578 , REFERENCE_645785156FDD8578 , RUST_7AF3FA1BF741A93C , REFERENCE_7AF3FA1BF741A93C , RUST_9D3F66A148E5C8A7 , REFERENCE_9D3F66A148E5C8A7 , RUST_D56293BA8D57301E , REFERENCE_D56293BA8D57301E , RUST_F388BEF569C62008 , REFERENCE_F388BEF569C62008 , RUST_FF7381F13FDD5BBD , REFERENCE_FF7381F13FDD5BBD , RUST_C5B2E38A9A9B1614 , REFERENCE_C5B2E38A9A9B1614 , RUST_3A4400F8379A6AAE , REFERENCE_3A4400F8379A6AAE , RUST_FCAB3517CFD75DB7 , REFERENCE_FCAB3517CFD75DB7 , RUST_140078E62E8EF39A , REFERENCE_140078E62E8EF39A , RUST_450CEA73990CFC7A , REFERENCE_450CEA73990CFC7A , RUST_6210801FD0FDF2BE , REFERENCE_6210801FD0FDF2BE , RUST_75FACC7BF9E1E70A , REFERENCE_75FACC7BF9E1E70A , RUST_AB0E42D571623914 , REFERENCE_AB0E42D571623914 , RUST_B27958706B83993C , REFERENCE_B27958706B83993C , RUST_ED391AA63FD42062 , REFERENCE_ED391AA63FD42062] , } , } ,);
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
