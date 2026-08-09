//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^([A-Za-z0-9](?:[A-Za-z0-9\\-]{0,48}[A-Za-z0-9])?)$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^([A-Za-z0-9](?:[A-Za-z0-9\\-]{0,48}[A-Za-z0-9])?)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^([ \\t]*(?:>[ \\t]*)*)([-+*]|[0-9]+[.)])([ \\t]+)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^([ \\t]*(?:>[ \\t]*)*)([-+*]|[0-9]+[.)])([ \\t]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([0-9]+)(\\.[0-9]+)?([a-zA-Z-%]+)$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([0-9]+)(\\.[0-9]+)?([a-zA-Z-%]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9])(\\.([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9]))*(\\.){1}$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9])(\\.([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9]))*(\\.){1}$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\\.([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\\.){0,1}$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\\.([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\\.){0,1}$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(0|[1-9][0-9]{0,9})(\\.[0-9]{1,3})?$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(0|[1-9][0-9]{0,9})(\\.[0-9]{1,3})?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\A[a-z0-9]([_\\.-]?[a-z0-9]+)*/[a-z0-9](([_\\.]?|-{0,2})[a-z0-9]+)*\\z",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\A[a-z0-9]([_\\.-]?[a-z0-9]+)*/[a-z0-9](([_\\.]?|-{0,2})[a-z0-9]+)*\\z",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^[A-Z][a-zA-Z0-9]*(\\/[a-zA-Z][a-zA-Z0-9]*)*$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^[A-Z][a-zA-Z0-9]*(\\/[a-zA-Z][a-zA-Z0-9]*)*$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*)*$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*)*$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-z][a-z0-9]*(-[a-z0-9]+)*$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-z][a-z0-9]*(-[a-z0-9]+)*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-z][a-z0-9]*(?:[.-][a-z0-9]+)*$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-z][a-z0-9]*(?:[.-][a-z0-9]+)*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[A-Za-z][A-Za-z0-9]*(?:-[A-Za-z0-9]+)*$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[A-Za-z][A-Za-z0-9]*(?:-[A-Za-z0-9]+)*$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z0-9]([-a-z0-9]*[a-z0-9])?$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z0-9]([-a-z0-9]*[a-z0-9])?$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[a-zA-Z0-9]([-_a-zA-Z0-9]*[a-zA-Z0-9])?$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[a-zA-Z0-9]([-_a-zA-Z0-9]*[a-zA-Z0-9])?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[a-z0-9]([-a-z0-9]*[a-z0-9])?(\\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[a-z0-9]([-a-z0-9]*[a-z0-9])?(\\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[A-Za-z0-9]([A-Za-z0-9._-]{0,251}[A-Za-z0-9])?$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[A-Za-z0-9]([A-Za-z0-9._-]{0,251}[A-Za-z0-9])?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[a-z0-9]([a-z0-9---]{0,98}[a-z0-9])?$",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^[a-z0-9]([a-z0-9---]{0,98}[a-z0-9])?$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^[a-zA-Z0-9]([a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?$",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^[a-zA-Z0-9]([a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?$",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\\.)+[a-zA-Z]{2,63}$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\\.)+[a-zA-Z]{2,63}$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(?:[~^][0-9]*)+$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?:[~^][0-9]*)+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\A[0-9]+(?:[.\\-][0-9]+)+\\z", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\A[0-9]+(?:[.\\-][0-9]+)+\\z", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[0-9]+(\\.[0-9]+){1,3}(-[0-9A-Za-z.]+)?$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[0-9]+(\\.[0-9]+){1,3}(-[0-9A-Za-z.]+)?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\A[a-z0-9]+([._-][a-z0-9]+)*(/[a-z0-9]+([._-][a-z0-9]+)*)*\\z",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\A[a-z0-9]+([._-][a-z0-9]+)*(/[a-z0-9]+([._-][a-z0-9]+)*)*\\z",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[a-z0-9]+(-[a-z0-9]+)*$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[a-z0-9]+(-[a-z0-9]+)*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16498usize,
        id: "42886f72f06da430",
        pattern: "^([A-Za-z0-9](?:[A-Za-z0-9\\-]{0,48}[A-Za-z0-9])?)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tagumasa/vorpalstacks/blob/0cd52f38e8269f9a9c84da0ac2dc06b782f89dce/internal/services/aws/appsync/validators.go#L310",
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
        index: 15617usize,
        id: "66274849691790e3",
        pattern: "^([ \\t]*(?:>[ \\t]*)*)([-+*]|[0-9]+[.)])([ \\t]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L16",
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
        index: 9658usize,
        id: "b482511cf4184a8e",
        pattern: "^([0-9]+)(\\.[0-9]+)?([a-zA-Z-%]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/tocss/sass/helpers.go",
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
        index: 9845usize,
        id: "feb14744c0a2a13c",
        pattern: "^([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9])(\\.([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]{0,61}[a-zA-Z0-9]))*(\\.){1}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/cert/cert.go",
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
        index: 9846usize,
        id: "3f10a0ece77fcd03",
        pattern: "^([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\\.([a-zA-Z0-9]|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\\.){0,1}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/cert/cert.go",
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
        index: 16480usize,
        id: "fd9911ee7c5509ac",
        pattern: "^(0|[1-9][0-9]{0,9})(\\.[0-9]{1,3})?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/starprince1234/Nebula-api/blob/64520f5cb7cbf7cdccd56e2142b54df4fc190715/internal/domain/credit.go#L12",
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
        index: 7139usize,
        id: "97ffe37b9e576a8e",
        pattern: "\\A[a-z0-9]([_\\.-]?[a-z0-9]+)*/[a-z0-9](([_\\.]?|-{0,2})[a-z0-9]+)*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/composer/metadata.go",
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
        index: 11467usize,
        id: "380068e42dce3e09",
        pattern: "^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/component/componenttest/configtest.go",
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
        index: 11161usize,
        id: "6674208b8c349ad3",
        pattern: "^[A-Z][a-zA-Z0-9]*(\\/[a-zA-Z][a-zA-Z0-9]*)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 16149usize,
        id: "d296d4e4f8116f91",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/novshi-tech/boid/blob/21dc3a54d6a9c2720ba800ee4b75c35db0ccac49/internal/integrationpack/manifest.go#L52",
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
        index: 16058usize,
        id: "ec0bac65e677e9c6",
        pattern: "^[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift-online/gecko/blob/c7b676427d9c87736e11c339217737c8a066c424/orlop/pkg/apiserver/aggregated/storage.go#L454",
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
        index: 16659usize,
        id: "e4d37405621bad54",
        pattern: "^[a-z][a-z0-9]*(-[a-z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/spekk-ai/spekk-cli/blob/76bd443d4a4e94d1c947e47e1fed2891c176f84b/internal/observation/observation.go#L112",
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
        index: 16661usize,
        id: "5beea86b27d2f94b",
        pattern: "^[a-z][a-z0-9]*(?:[.-][a-z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openhoo/hoolicy/blob/ed1716537820eba78ddaab727bedadec0c3ca59b/sdk/types.go#L21",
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
        index: 16424usize,
        id: "792e5e058803958b",
        pattern: "^[A-Za-z][A-Za-z0-9]*(?:-[A-Za-z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/codesigning/trusted_signing_account_data_source.go#L43",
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
        index: 11457usize,
        id: "30314862069e63f2",
        pattern: "^[a-z0-9]([-a-z0-9]*[a-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/kube/kube.go",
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
        index: 11519usize,
        id: "5f86685818abe6fb",
        pattern: "^[a-zA-Z0-9]([-_a-zA-Z0-9]*[a-zA-Z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 11459usize,
        id: "d2a709695f66b9c2",
        pattern: "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/internal/skills/discovery/discovery.go",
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
        index: 11458usize,
        id: "84f5e16c6ef63b96",
        pattern: "^[a-z0-9]([-a-z0-9]*[a-z0-9])?(\\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/chart/v3/util/validate_name.go",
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
        index: 16340usize,
        id: "1fa7a83f08f0de0d",
        pattern: "^[A-Za-z0-9]([A-Za-z0-9._-]{0,251}[A-Za-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Wayy01/Just-Dashboard/blob/64e3ad92c8f8fab24d0f6d18af7ced288759aed6/backend/internal/netsec/diag.go#L47",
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
        index: 16523usize,
        id: "30e6365f6bf5891f",
        pattern: "^[a-z0-9]([a-z0-9---]{0,98}[a-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/roachpb/tenant.go#L190",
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
        index: 16662usize,
        id: "d673b59338043974",
        pattern: "^[a-zA-Z0-9]([a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/project/git.go#L23",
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
        index: 16179usize,
        id: "5419622609a0e994",
        pattern: "^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/entity/models/bedrock.go#L78",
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
        index: 15895usize,
        id: "bf260f5fcf508e69",
        pattern: "^[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/entireio/cli/blob/60773bd4b89e487a897958b00a1d168a7ea5aa01/cmd/entire/cli/dispatch/repo_url.go#L9",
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
        index: 9840usize,
        id: "34200afd78202dd0",
        pattern: "^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\\.)+[a-zA-Z]{2,63}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/whois/whois.go",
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
        index: 9164usize,
        id: "e9e1e08c99fd8550",
        pattern: "^(?:[~^][0-9]*)+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/common/compare.go",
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
        index: 7102usize,
        id: "2434d22fd490cdae",
        pattern: "\\A[0-9]+(?:[.\\-][0-9]+)+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/cran/metadata.go",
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
        index: 16144usize,
        id: "42dad5610c2f3d36",
        pattern: "^[0-9]+(\\.[0-9]+){1,3}(-[0-9A-Za-z.]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tickernelz/sub2api/blob/90c61ade011af1269b330fccf34389d6540111da/backend/internal/service/openai_codex_identity.go#L22",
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
        index: 15935usize,
        id: "df9cb259d3b0a622",
        pattern: "^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/HealthLedgerNetwork/Hyperledger-Fabric/blob/a928a7296dc37ba38b3b48528595bd8684ab5d4f/core/scc/lscc/lscc.go#L54",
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
        index: 7140usize,
        id: "5343bf5cb7ad1242",
        pattern: "\\A[a-z0-9]+([._-][a-z0-9]+)*(/[a-z0-9]+([._-][a-z0-9]+)*)*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/container/container.go",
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
        index: 11463usize,
        id: "c1e0650c75770e8b",
        pattern: "^[a-z0-9]+(-[a-z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/physical/azure/azure.go",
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
        index: 15762usize,
        id: "d61279dc704af0cb",
        pattern: "^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/pkg/util/cdcutil/cdc.go#L54",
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
        index: 16617usize,
        id: "a2682d03d0f02b15",
        pattern: "^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wendylabsinc/WendyOS/blob/3d45835bb0a8d264f2f80f33e0a7ac7e1cf77621/go/internal/agent/containerd/helpers_test.go#L35",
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
    fn setup_rust_42886f72f06da430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42886F72F06DA430,
        GROUP_NAME,
        "count_rust_a_za_z0_9_42886f72f06da430"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42886f72f06da430)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42886f72f06da430)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42886f72f06da430)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42886f72f06da430)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42886f72f06da430)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42886f72f06da430)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42886f72f06da430)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42886f72f06da430)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42886f72f06da430)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42886f72f06da430)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42886f72f06da430)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42886f72f06da430)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42886f72f06da430)]
    fn rust_42886f72f06da430(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42886f72f06da430"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42886f72f06da430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42886F72F06DA430,
        GROUP_NAME,
        "count_rust_a_za_z0_9_42886f72f06da430"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42886f72f06da430)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42886f72f06da430)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42886f72f06da430)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42886f72f06da430)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42886f72f06da430)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42886f72f06da430)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42886f72f06da430)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42886f72f06da430)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42886f72f06da430)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42886f72f06da430)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42886f72f06da430)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42886f72f06da430)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42886f72f06da430)]
    fn reference_42886f72f06da430(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42886f72f06da430"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66274849691790e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66274849691790E3,
        GROUP_NAME,
        "count_rust_t_t_0_9_66274849691790e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66274849691790e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66274849691790e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66274849691790e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66274849691790e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66274849691790e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66274849691790e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66274849691790e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66274849691790e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66274849691790e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66274849691790e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66274849691790e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66274849691790e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66274849691790e3)]
    fn rust_66274849691790e3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66274849691790e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66274849691790e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66274849691790E3,
        GROUP_NAME,
        "count_rust_t_t_0_9_66274849691790e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66274849691790e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66274849691790e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66274849691790e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66274849691790e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66274849691790e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66274849691790e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66274849691790e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66274849691790e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66274849691790e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66274849691790e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66274849691790e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66274849691790e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66274849691790e3)]
    fn reference_66274849691790e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66274849691790e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b482511cf4184a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B482511CF4184A8E,
        GROUP_NAME,
        "count_rust_0_9_0_9_b482511cf4184a8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b482511cf4184a8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b482511cf4184a8e)]
    fn rust_b482511cf4184a8e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b482511cf4184a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b482511cf4184a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B482511CF4184A8E,
        GROUP_NAME,
        "count_rust_0_9_0_9_b482511cf4184a8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b482511cf4184a8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b482511cf4184a8e)]
    fn reference_b482511cf4184a8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b482511cf4184a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_feb14744c0a2a13c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEB14744C0A2A13C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_feb14744c0a2a13c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_feb14744c0a2a13c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_feb14744c0a2a13c)]
    fn rust_feb14744c0a2a13c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_feb14744c0a2a13c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_feb14744c0a2a13c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEB14744C0A2A13C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_feb14744c0a2a13c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_feb14744c0a2a13c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_feb14744c0a2a13c)]
    fn reference_feb14744c0a2a13c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_feb14744c0a2a13c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f10a0ece77fcd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F10A0ECE77FCD03,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3f10a0ece77fcd03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f10a0ece77fcd03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f10a0ece77fcd03)]
    fn rust_3f10a0ece77fcd03(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f10a0ece77fcd03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f10a0ece77fcd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F10A0ECE77FCD03,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3f10a0ece77fcd03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f10a0ece77fcd03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f10a0ece77fcd03)]
    fn reference_3f10a0ece77fcd03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f10a0ece77fcd03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd9911ee7c5509ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD9911EE7C5509AC,
        GROUP_NAME,
        "count_rust_0_1_9_0_fd9911ee7c5509ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd9911ee7c5509ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd9911ee7c5509ac)]
    fn rust_fd9911ee7c5509ac(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd9911ee7c5509ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd9911ee7c5509ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD9911EE7C5509AC,
        GROUP_NAME,
        "count_rust_0_1_9_0_fd9911ee7c5509ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd9911ee7c5509ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd9911ee7c5509ac)]
    fn reference_fd9911ee7c5509ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd9911ee7c5509ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97ffe37b9e576a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97FFE37B9E576A8E,
        GROUP_NAME,
        "count_rust_a_a_z0_9_97ffe37b9e576a8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97ffe37b9e576a8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97ffe37b9e576a8e)]
    fn rust_97ffe37b9e576a8e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97ffe37b9e576a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97ffe37b9e576a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97FFE37B9E576A8E,
        GROUP_NAME,
        "count_rust_a_a_z0_9_97ffe37b9e576a8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97ffe37b9e576a8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97ffe37b9e576a8e)]
    fn reference_97ffe37b9e576a8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97ffe37b9e576a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_380068e42dce3e09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_380068E42DCE3E09,
        GROUP_NAME,
        "count_rust_a_z0_9_a_380068e42dce3e09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_380068e42dce3e09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_380068e42dce3e09)]
    fn rust_380068e42dce3e09(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_380068e42dce3e09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_380068e42dce3e09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_380068E42DCE3E09,
        GROUP_NAME,
        "count_rust_a_z0_9_a_380068e42dce3e09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_380068e42dce3e09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_380068e42dce3e09)]
    fn reference_380068e42dce3e09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_380068e42dce3e09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6674208b8c349ad3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6674208B8C349AD3,
        GROUP_NAME,
        "count_rust_a_z_a_za_6674208b8c349ad3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6674208b8c349ad3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6674208b8c349ad3)]
    fn rust_6674208b8c349ad3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6674208b8c349ad3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6674208b8c349ad3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6674208B8C349AD3,
        GROUP_NAME,
        "count_rust_a_z_a_za_6674208b8c349ad3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6674208b8c349ad3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6674208b8c349ad3)]
    fn reference_6674208b8c349ad3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6674208b8c349ad3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d296d4e4f8116f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D296D4E4F8116F91,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d296d4e4f8116f91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d296d4e4f8116f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d296d4e4f8116f91)]
    fn rust_d296d4e4f8116f91(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d296d4e4f8116f91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d296d4e4f8116f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D296D4E4F8116F91,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d296d4e4f8116f91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d296d4e4f8116f91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d296d4e4f8116f91)]
    fn reference_d296d4e4f8116f91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d296d4e4f8116f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec0bac65e677e9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC0BAC65E677E9C6,
        GROUP_NAME,
        "count_rust_a_za_z_a_ec0bac65e677e9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec0bac65e677e9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec0bac65e677e9c6)]
    fn rust_ec0bac65e677e9c6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec0bac65e677e9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec0bac65e677e9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC0BAC65E677E9C6,
        GROUP_NAME,
        "count_rust_a_za_z_a_ec0bac65e677e9c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec0bac65e677e9c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec0bac65e677e9c6)]
    fn reference_ec0bac65e677e9c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec0bac65e677e9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4d37405621bad54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4D37405621BAD54,
        GROUP_NAME,
        "count_rust_a_z_a_z0_e4d37405621bad54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4d37405621bad54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4d37405621bad54)]
    fn rust_e4d37405621bad54(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4d37405621bad54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4d37405621bad54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4D37405621BAD54,
        GROUP_NAME,
        "count_rust_a_z_a_z0_e4d37405621bad54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4d37405621bad54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4d37405621bad54)]
    fn reference_e4d37405621bad54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4d37405621bad54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5beea86b27d2f94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BEEA86B27D2F94B,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5beea86b27d2f94b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5beea86b27d2f94b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5beea86b27d2f94b)]
    fn rust_5beea86b27d2f94b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5beea86b27d2f94b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5beea86b27d2f94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BEEA86B27D2F94B,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5beea86b27d2f94b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5beea86b27d2f94b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5beea86b27d2f94b)]
    fn reference_5beea86b27d2f94b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5beea86b27d2f94b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_792e5e058803958b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_792E5E058803958B,
        GROUP_NAME,
        "count_rust_a_za_z_a_792e5e058803958b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_792e5e058803958b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_792e5e058803958b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_792e5e058803958b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_792e5e058803958b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_792e5e058803958b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_792e5e058803958b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_792e5e058803958b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_792e5e058803958b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_792e5e058803958b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_792e5e058803958b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_792e5e058803958b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_792e5e058803958b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_792e5e058803958b)]
    fn rust_792e5e058803958b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_792e5e058803958b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_792e5e058803958b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_792E5E058803958B,
        GROUP_NAME,
        "count_rust_a_za_z_a_792e5e058803958b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_792e5e058803958b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_792e5e058803958b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_792e5e058803958b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_792e5e058803958b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_792e5e058803958b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_792e5e058803958b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_792e5e058803958b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_792e5e058803958b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_792e5e058803958b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_792e5e058803958b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_792e5e058803958b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_792e5e058803958b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_792e5e058803958b)]
    fn reference_792e5e058803958b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_792e5e058803958b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30314862069e63f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30314862069E63F2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_30314862069e63f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30314862069e63f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30314862069e63f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30314862069e63f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30314862069e63f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30314862069e63f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30314862069e63f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30314862069e63f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30314862069e63f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30314862069e63f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30314862069e63f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30314862069e63f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30314862069e63f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30314862069e63f2)]
    fn rust_30314862069e63f2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30314862069e63f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30314862069e63f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30314862069E63F2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_30314862069e63f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30314862069e63f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30314862069e63f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30314862069e63f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30314862069e63f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30314862069e63f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30314862069e63f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30314862069e63f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30314862069e63f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30314862069e63f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30314862069e63f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30314862069e63f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30314862069e63f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30314862069e63f2)]
    fn reference_30314862069e63f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30314862069e63f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f86685818abe6fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F86685818ABE6FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5f86685818abe6fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f86685818abe6fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f86685818abe6fb)]
    fn rust_5f86685818abe6fb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f86685818abe6fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f86685818abe6fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F86685818ABE6FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5f86685818abe6fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f86685818abe6fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f86685818abe6fb)]
    fn reference_5f86685818abe6fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f86685818abe6fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2a709695f66b9c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2A709695F66B9C2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_d2a709695f66b9c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2a709695f66b9c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2a709695f66b9c2)]
    fn rust_d2a709695f66b9c2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2a709695f66b9c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2a709695f66b9c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2A709695F66B9C2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_d2a709695f66b9c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2a709695f66b9c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2a709695f66b9c2)]
    fn reference_d2a709695f66b9c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2a709695f66b9c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84f5e16c6ef63b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84F5E16C6EF63B96,
        GROUP_NAME,
        "count_rust_a_z0_9_a_84f5e16c6ef63b96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84f5e16c6ef63b96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84f5e16c6ef63b96)]
    fn rust_84f5e16c6ef63b96(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84f5e16c6ef63b96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84f5e16c6ef63b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84F5E16C6EF63B96,
        GROUP_NAME,
        "count_rust_a_z0_9_a_84f5e16c6ef63b96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84f5e16c6ef63b96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84f5e16c6ef63b96)]
    fn reference_84f5e16c6ef63b96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84f5e16c6ef63b96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fa7a83f08f0de0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FA7A83F08F0DE0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1fa7a83f08f0de0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fa7a83f08f0de0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fa7a83f08f0de0d)]
    fn rust_1fa7a83f08f0de0d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fa7a83f08f0de0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fa7a83f08f0de0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FA7A83F08F0DE0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1fa7a83f08f0de0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fa7a83f08f0de0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fa7a83f08f0de0d)]
    fn reference_1fa7a83f08f0de0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fa7a83f08f0de0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30e6365f6bf5891f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30E6365F6BF5891F,
        GROUP_NAME,
        "count_go_a_z0_9_a_30e6365f6bf5891f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::space_run(args = (8usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::alternating(args = (10usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30e6365f6bf5891f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30e6365f6bf5891f)]
    fn native_30e6365f6bf5891f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30e6365f6bf5891f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30e6365f6bf5891f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30E6365F6BF5891F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_30e6365f6bf5891f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30e6365f6bf5891f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30e6365f6bf5891f)]
    fn rust_30e6365f6bf5891f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30e6365f6bf5891f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30e6365f6bf5891f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30E6365F6BF5891F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_30e6365f6bf5891f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30e6365f6bf5891f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30e6365f6bf5891f)]
    fn reference_30e6365f6bf5891f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30e6365f6bf5891f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d673b59338043974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D673B59338043974,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d673b59338043974"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d673b59338043974)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d673b59338043974)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d673b59338043974)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d673b59338043974)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d673b59338043974)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d673b59338043974)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d673b59338043974)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d673b59338043974)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d673b59338043974)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d673b59338043974)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d673b59338043974)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d673b59338043974)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d673b59338043974)]
    fn rust_d673b59338043974(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d673b59338043974"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d673b59338043974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D673B59338043974,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d673b59338043974"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d673b59338043974)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d673b59338043974)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d673b59338043974)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d673b59338043974)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d673b59338043974)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d673b59338043974)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d673b59338043974)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d673b59338043974)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d673b59338043974)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d673b59338043974)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d673b59338043974)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d673b59338043974)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d673b59338043974)]
    fn reference_d673b59338043974(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d673b59338043974"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5419622609a0e994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5419622609A0E994,
        GROUP_NAME,
        "count_rust_a_z0_9_a_5419622609a0e994"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5419622609a0e994)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5419622609a0e994)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5419622609a0e994)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5419622609a0e994)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5419622609a0e994)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5419622609a0e994)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5419622609a0e994)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5419622609a0e994)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5419622609a0e994)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5419622609a0e994)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5419622609a0e994)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5419622609a0e994)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5419622609a0e994)]
    fn rust_5419622609a0e994(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5419622609a0e994"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5419622609a0e994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5419622609A0E994,
        GROUP_NAME,
        "count_rust_a_z0_9_a_5419622609a0e994"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5419622609a0e994)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5419622609a0e994)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5419622609a0e994)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5419622609a0e994)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5419622609a0e994)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5419622609a0e994)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5419622609a0e994)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5419622609a0e994)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5419622609a0e994)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5419622609a0e994)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5419622609a0e994)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5419622609a0e994)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5419622609a0e994)]
    fn reference_5419622609a0e994(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5419622609a0e994"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf260f5fcf508e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF260F5FCF508E69,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bf260f5fcf508e69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf260f5fcf508e69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf260f5fcf508e69)]
    fn rust_bf260f5fcf508e69(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf260f5fcf508e69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf260f5fcf508e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF260F5FCF508E69,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bf260f5fcf508e69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf260f5fcf508e69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf260f5fcf508e69)]
    fn reference_bf260f5fcf508e69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf260f5fcf508e69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34200afd78202dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34200AFD78202DD0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_34200afd78202dd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34200afd78202dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34200afd78202dd0)]
    fn rust_34200afd78202dd0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34200afd78202dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34200afd78202dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34200AFD78202DD0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_34200afd78202dd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34200afd78202dd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34200afd78202dd0)]
    fn reference_34200afd78202dd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34200afd78202dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9e1e08c99fd8550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9E1E08C99FD8550, GROUP_NAME, "count_rust_0_9_e9e1e08c99fd8550")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9e1e08c99fd8550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9e1e08c99fd8550)]
    fn rust_e9e1e08c99fd8550(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9e1e08c99fd8550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9e1e08c99fd8550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9E1E08C99FD8550,
        GROUP_NAME,
        "count_rust_0_9_e9e1e08c99fd8550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9e1e08c99fd8550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9e1e08c99fd8550)]
    fn reference_e9e1e08c99fd8550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9e1e08c99fd8550"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2434d22fd490cdae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2434D22FD490CDAE,
        GROUP_NAME,
        "count_rust_a_0_9_0_2434d22fd490cdae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2434d22fd490cdae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2434d22fd490cdae)]
    fn rust_2434d22fd490cdae(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2434d22fd490cdae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2434d22fd490cdae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2434D22FD490CDAE,
        GROUP_NAME,
        "count_rust_a_0_9_0_2434d22fd490cdae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2434d22fd490cdae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2434d22fd490cdae)]
    fn reference_2434d22fd490cdae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2434d22fd490cdae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42dad5610c2f3d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42DAD5610C2F3D36,
        GROUP_NAME,
        "count_rust_0_9_0_9_42dad5610c2f3d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42dad5610c2f3d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42dad5610c2f3d36)]
    fn rust_42dad5610c2f3d36(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42dad5610c2f3d36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42dad5610c2f3d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42DAD5610C2F3D36,
        GROUP_NAME,
        "count_rust_0_9_0_9_42dad5610c2f3d36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42dad5610c2f3d36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42dad5610c2f3d36)]
    fn reference_42dad5610c2f3d36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42dad5610c2f3d36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df9cb259d3b0a622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF9CB259D3B0A622,
        GROUP_NAME,
        "count_rust_a_za_z0_9_df9cb259d3b0a622"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df9cb259d3b0a622)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df9cb259d3b0a622)]
    fn rust_df9cb259d3b0a622(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df9cb259d3b0a622"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df9cb259d3b0a622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF9CB259D3B0A622,
        GROUP_NAME,
        "count_rust_a_za_z0_9_df9cb259d3b0a622"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df9cb259d3b0a622)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df9cb259d3b0a622)]
    fn reference_df9cb259d3b0a622(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df9cb259d3b0a622"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5343bf5cb7ad1242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5343BF5CB7AD1242,
        GROUP_NAME,
        "count_rust_a_a_z0_9_5343bf5cb7ad1242"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5343bf5cb7ad1242)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5343bf5cb7ad1242)]
    fn rust_5343bf5cb7ad1242(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5343bf5cb7ad1242"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5343bf5cb7ad1242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5343BF5CB7AD1242,
        GROUP_NAME,
        "count_rust_a_a_z0_9_5343bf5cb7ad1242"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5343bf5cb7ad1242)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5343bf5cb7ad1242)]
    fn reference_5343bf5cb7ad1242(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5343bf5cb7ad1242"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1e0650c75770e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1E0650C75770E8B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_c1e0650c75770e8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1e0650c75770e8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1e0650c75770e8b)]
    fn rust_c1e0650c75770e8b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1e0650c75770e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1e0650c75770e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1E0650C75770E8B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_c1e0650c75770e8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1e0650c75770e8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1e0650c75770e8b)]
    fn reference_c1e0650c75770e8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1e0650c75770e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d61279dc704af0cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D61279DC704AF0CB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d61279dc704af0cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d61279dc704af0cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d61279dc704af0cb)]
    fn rust_d61279dc704af0cb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d61279dc704af0cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d61279dc704af0cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D61279DC704AF0CB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d61279dc704af0cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d61279dc704af0cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d61279dc704af0cb)]
    fn reference_d61279dc704af0cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d61279dc704af0cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2682d03d0f02b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2682D03D0F02B15,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2682d03d0f02b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2682d03d0f02b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2682d03d0f02b15)]
    fn rust_a2682d03d0f02b15(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2682d03d0f02b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2682d03d0f02b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2682D03D0F02B15,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2682d03d0f02b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2682d03d0f02b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2682d03d0f02b15)]
    fn reference_a2682d03d0f02b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2682d03d0f02b15"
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
                criterion::BenchmarkId::new(RUST_42886F72F06DA430.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42886f72f06da430(regime);
                    bencher.iter(|| rust_42886f72f06da430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42886F72F06DA430.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42886f72f06da430(regime);
                    bencher.iter(|| reference_42886f72f06da430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66274849691790E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66274849691790e3(regime);
                    bencher.iter(|| rust_66274849691790e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66274849691790E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66274849691790e3(regime);
                    bencher.iter(|| reference_66274849691790e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B482511CF4184A8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b482511cf4184a8e(regime);
                    bencher.iter(|| rust_b482511cf4184a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B482511CF4184A8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b482511cf4184a8e(regime);
                    bencher.iter(|| reference_b482511cf4184a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEB14744C0A2A13C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_feb14744c0a2a13c(regime);
                    bencher.iter(|| rust_feb14744c0a2a13c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEB14744C0A2A13C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_feb14744c0a2a13c(regime);
                    bencher.iter(|| reference_feb14744c0a2a13c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F10A0ECE77FCD03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f10a0ece77fcd03(regime);
                    bencher.iter(|| rust_3f10a0ece77fcd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F10A0ECE77FCD03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f10a0ece77fcd03(regime);
                    bencher.iter(|| reference_3f10a0ece77fcd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD9911EE7C5509AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd9911ee7c5509ac(regime);
                    bencher.iter(|| rust_fd9911ee7c5509ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD9911EE7C5509AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd9911ee7c5509ac(regime);
                    bencher.iter(|| reference_fd9911ee7c5509ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97FFE37B9E576A8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97ffe37b9e576a8e(regime);
                    bencher.iter(|| rust_97ffe37b9e576a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97FFE37B9E576A8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97ffe37b9e576a8e(regime);
                    bencher.iter(|| reference_97ffe37b9e576a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_380068E42DCE3E09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_380068e42dce3e09(regime);
                    bencher.iter(|| rust_380068e42dce3e09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_380068E42DCE3E09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_380068e42dce3e09(regime);
                    bencher.iter(|| reference_380068e42dce3e09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6674208B8C349AD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6674208b8c349ad3(regime);
                    bencher.iter(|| rust_6674208b8c349ad3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6674208B8C349AD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6674208b8c349ad3(regime);
                    bencher.iter(|| reference_6674208b8c349ad3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D296D4E4F8116F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d296d4e4f8116f91(regime);
                    bencher.iter(|| rust_d296d4e4f8116f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D296D4E4F8116F91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d296d4e4f8116f91(regime);
                    bencher.iter(|| reference_d296d4e4f8116f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC0BAC65E677E9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec0bac65e677e9c6(regime);
                    bencher.iter(|| rust_ec0bac65e677e9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC0BAC65E677E9C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec0bac65e677e9c6(regime);
                    bencher.iter(|| reference_ec0bac65e677e9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4D37405621BAD54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4d37405621bad54(regime);
                    bencher.iter(|| rust_e4d37405621bad54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4D37405621BAD54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4d37405621bad54(regime);
                    bencher.iter(|| reference_e4d37405621bad54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BEEA86B27D2F94B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5beea86b27d2f94b(regime);
                    bencher.iter(|| rust_5beea86b27d2f94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BEEA86B27D2F94B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5beea86b27d2f94b(regime);
                    bencher.iter(|| reference_5beea86b27d2f94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_792E5E058803958B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_792e5e058803958b(regime);
                    bencher.iter(|| rust_792e5e058803958b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_792E5E058803958B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_792e5e058803958b(regime);
                    bencher.iter(|| reference_792e5e058803958b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30314862069E63F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30314862069e63f2(regime);
                    bencher.iter(|| rust_30314862069e63f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30314862069E63F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30314862069e63f2(regime);
                    bencher.iter(|| reference_30314862069e63f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F86685818ABE6FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f86685818abe6fb(regime);
                    bencher.iter(|| rust_5f86685818abe6fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F86685818ABE6FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f86685818abe6fb(regime);
                    bencher.iter(|| reference_5f86685818abe6fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2A709695F66B9C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2a709695f66b9c2(regime);
                    bencher.iter(|| rust_d2a709695f66b9c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2A709695F66B9C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2a709695f66b9c2(regime);
                    bencher.iter(|| reference_d2a709695f66b9c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84F5E16C6EF63B96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84f5e16c6ef63b96(regime);
                    bencher.iter(|| rust_84f5e16c6ef63b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84F5E16C6EF63B96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84f5e16c6ef63b96(regime);
                    bencher.iter(|| reference_84f5e16c6ef63b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FA7A83F08F0DE0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fa7a83f08f0de0d(regime);
                    bencher.iter(|| rust_1fa7a83f08f0de0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FA7A83F08F0DE0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fa7a83f08f0de0d(regime);
                    bencher.iter(|| reference_1fa7a83f08f0de0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30E6365F6BF5891F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30e6365f6bf5891f(regime);
                    bencher.iter(|| native_30e6365f6bf5891f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30E6365F6BF5891F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30e6365f6bf5891f(regime);
                    bencher.iter(|| rust_30e6365f6bf5891f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30E6365F6BF5891F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30e6365f6bf5891f(regime);
                    bencher.iter(|| reference_30e6365f6bf5891f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D673B59338043974.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d673b59338043974(regime);
                    bencher.iter(|| rust_d673b59338043974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D673B59338043974.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d673b59338043974(regime);
                    bencher.iter(|| reference_d673b59338043974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5419622609A0E994.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5419622609a0e994(regime);
                    bencher.iter(|| rust_5419622609a0e994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5419622609A0E994.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5419622609a0e994(regime);
                    bencher.iter(|| reference_5419622609a0e994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF260F5FCF508E69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf260f5fcf508e69(regime);
                    bencher.iter(|| rust_bf260f5fcf508e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF260F5FCF508E69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf260f5fcf508e69(regime);
                    bencher.iter(|| reference_bf260f5fcf508e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34200AFD78202DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34200afd78202dd0(regime);
                    bencher.iter(|| rust_34200afd78202dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34200AFD78202DD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34200afd78202dd0(regime);
                    bencher.iter(|| reference_34200afd78202dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9E1E08C99FD8550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9e1e08c99fd8550(regime);
                    bencher.iter(|| rust_e9e1e08c99fd8550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9E1E08C99FD8550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9e1e08c99fd8550(regime);
                    bencher.iter(|| reference_e9e1e08c99fd8550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2434D22FD490CDAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2434d22fd490cdae(regime);
                    bencher.iter(|| rust_2434d22fd490cdae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2434D22FD490CDAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2434d22fd490cdae(regime);
                    bencher.iter(|| reference_2434d22fd490cdae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42DAD5610C2F3D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42dad5610c2f3d36(regime);
                    bencher.iter(|| rust_42dad5610c2f3d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42DAD5610C2F3D36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42dad5610c2f3d36(regime);
                    bencher.iter(|| reference_42dad5610c2f3d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF9CB259D3B0A622.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df9cb259d3b0a622(regime);
                    bencher.iter(|| rust_df9cb259d3b0a622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF9CB259D3B0A622.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df9cb259d3b0a622(regime);
                    bencher.iter(|| reference_df9cb259d3b0a622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5343BF5CB7AD1242.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5343bf5cb7ad1242(regime);
                    bencher.iter(|| rust_5343bf5cb7ad1242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5343BF5CB7AD1242.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5343bf5cb7ad1242(regime);
                    bencher.iter(|| reference_5343bf5cb7ad1242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1E0650C75770E8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1e0650c75770e8b(regime);
                    bencher.iter(|| rust_c1e0650c75770e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1E0650C75770E8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1e0650c75770e8b(regime);
                    bencher.iter(|| reference_c1e0650c75770e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D61279DC704AF0CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d61279dc704af0cb(regime);
                    bencher.iter(|| rust_d61279dc704af0cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D61279DC704AF0CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d61279dc704af0cb(regime);
                    bencher.iter(|| reference_d61279dc704af0cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2682D03D0F02B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2682d03d0f02b15(regime);
                    bencher.iter(|| rust_a2682d03d0f02b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2682D03D0F02B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2682d03d0f02b15(regime);
                    bencher.iter(|| reference_a2682d03d0f02b15(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_42886F72F06DA430 , REFERENCE_42886F72F06DA430 , RUST_66274849691790E3 , REFERENCE_66274849691790E3 , RUST_B482511CF4184A8E , REFERENCE_B482511CF4184A8E , RUST_FEB14744C0A2A13C , REFERENCE_FEB14744C0A2A13C , RUST_3F10A0ECE77FCD03 , REFERENCE_3F10A0ECE77FCD03 , RUST_FD9911EE7C5509AC , REFERENCE_FD9911EE7C5509AC , RUST_97FFE37B9E576A8E , REFERENCE_97FFE37B9E576A8E , RUST_380068E42DCE3E09 , REFERENCE_380068E42DCE3E09 , RUST_6674208B8C349AD3 , REFERENCE_6674208B8C349AD3 , RUST_D296D4E4F8116F91 , REFERENCE_D296D4E4F8116F91 , RUST_EC0BAC65E677E9C6 , REFERENCE_EC0BAC65E677E9C6 , RUST_E4D37405621BAD54 , REFERENCE_E4D37405621BAD54 , RUST_5BEEA86B27D2F94B , REFERENCE_5BEEA86B27D2F94B , RUST_792E5E058803958B , REFERENCE_792E5E058803958B , RUST_30314862069E63F2 , REFERENCE_30314862069E63F2 , RUST_5F86685818ABE6FB , REFERENCE_5F86685818ABE6FB , RUST_D2A709695F66B9C2 , REFERENCE_D2A709695F66B9C2 , RUST_84F5E16C6EF63B96 , REFERENCE_84F5E16C6EF63B96 , RUST_1FA7A83F08F0DE0D , REFERENCE_1FA7A83F08F0DE0D , NATIVE_30E6365F6BF5891F , RUST_30E6365F6BF5891F , REFERENCE_30E6365F6BF5891F , RUST_D673B59338043974 , REFERENCE_D673B59338043974 , RUST_5419622609A0E994 , REFERENCE_5419622609A0E994 , RUST_BF260F5FCF508E69 , REFERENCE_BF260F5FCF508E69 , RUST_34200AFD78202DD0 , REFERENCE_34200AFD78202DD0 , RUST_E9E1E08C99FD8550 , REFERENCE_E9E1E08C99FD8550 , RUST_2434D22FD490CDAE , REFERENCE_2434D22FD490CDAE , RUST_42DAD5610C2F3D36 , REFERENCE_42DAD5610C2F3D36 , RUST_DF9CB259D3B0A622 , REFERENCE_DF9CB259D3B0A622 , RUST_5343BF5CB7AD1242 , REFERENCE_5343BF5CB7AD1242 , RUST_C1E0650C75770E8B , REFERENCE_C1E0650C75770E8B , RUST_D61279DC704AF0CB , REFERENCE_D61279DC704AF0CB , RUST_A2682D03D0F02B15 , REFERENCE_A2682D03D0F02B15] , } , } ,);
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
