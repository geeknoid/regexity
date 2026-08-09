//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^[_A-Za-z][_0-9A-Za-z]*$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[_A-Za-z][_0-9A-Za-z]*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[A-Za-z0-9][A-Za-z0-9_.:-]*$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[A-Za-z0-9][A-Za-z0-9_.:-]*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z][a-zA-Z0-9_]*$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z][a-zA-Z0-9_]*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\A[a-zA-Z0-9][a-zA-Z0-9.~+_-]*\\z", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\A[a-zA-Z0-9][a-zA-Z0-9.~+_-]*\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-z0-9][a-z0-9_-]*$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-z0-9][a-z0-9_-]*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[A-Z][a-zA-Z0-9_]*$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[A-Z][a-zA-Z0-9_]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\A[a-zA-Z_][a-zA-Z0-9_]*\\z", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\A[a-zA-Z_][a-zA-Z0-9_]*\\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-zA-Z0-9][a-zA-Z0-9._-]*$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-zA-Z0-9][a-zA-Z0-9._-]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z0-9][a-zA-Z0-9._\\- ]*$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z0-9][a-zA-Z0-9._\\- ]*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z0-9_][-.a-zA-Z0-9_]*$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z0-9_][-.a-zA-Z0-9_]*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\A[a-zA-Z][a-zA-Z0-9\\.]*[a-zA-Z0-9]\\z",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\A[a-zA-Z][a-zA-Z0-9\\.]*[a-zA-Z0-9]\\z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[a-zA-Z][a-zA-Z0-9\\-]*[a-zA-Z0-9]$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[a-zA-Z][a-zA-Z0-9\\-]*[a-zA-Z0-9]$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[|>][0-9]*[+-]?$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[|>][0-9]*[+-]?$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z_][a-zA-Z0-9_-]*:", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z_][a-zA-Z0-9_-]*:", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[a-z0-9]([a-z0-9\\-]){0,61}[a-z0-9]$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[a-z0-9]([a-z0-9\\-]){0,61}[a-z0-9]$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z0-9][a-z0-9._-]{0,127}$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z0-9][a-z0-9._-]{0,127}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z0-9][A-Za-z0-9._+-]{0,63}$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z0-9][A-Za-z0-9._+-]{0,63}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\A[a-zA-Z0-9][a-zA-Z0-9-_]{0,99}\\z",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\A[a-zA-Z0-9][a-zA-Z0-9-_]{0,99}\\z",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-z][a-z0-9_.-]{0,63}$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-z][a-z0-9_.-]{0,63}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[A-Za-z_][A-Za-z0-9_]{0,31}$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[A-Za-z_][A-Za-z0-9_]{0,31}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-zA-Z][0-9a-zA-Z_]{0,62}$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z][0-9a-zA-Z_]{0,62}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\A[a-zA-Z0-9][a-zA-Z0-9-]{0,38}\\z",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\A[a-zA-Z0-9][a-zA-Z0-9-]{0,38}\\z",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\A[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}\\z",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\A[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}\\z",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-z0-9][a-z0-9-]{0,30}$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-z0-9][a-z0-9-]{0,30}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\A[a-zA-Z][a-zA-Z0-9-_]{0,63}\\z", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\A[a-zA-Z][a-zA-Z0-9-_]{0,63}\\z", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[a-zA-Z0-9][a-zA-Z0-9-]{0,13}[a-zA-Z0-9]$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[a-zA-Z0-9][a-zA-Z0-9-]{0,13}[a-zA-Z0-9]$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[a-zA-Z]\\:\\\\?$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[a-zA-Z]\\:\\\\?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[0-9]+", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[0-9]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[A-Za-z0-9-_]+$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[A-Za-z0-9-_]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[a-z0-9_]+$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[a-z0-9_]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[a-zA-Z0-9-]+$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[a-zA-Z0-9-]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16331usize,
        id: "866a6435a1eaa8ab",
        pattern: "^[_A-Za-z][_0-9A-Za-z]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/polymetrics-ai/cli/blob/813f457a925f7ee3fe3bea101a43e445992c8552/internal/connectors/engine/bundle.go#L29",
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
        index: 16333usize,
        id: "9a8a314305929133",
        pattern: "^[A-Za-z0-9][A-Za-z0-9_.:-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/polymetrics-ai/cli/blob/813f457a925f7ee3fe3bea101a43e445992c8552/internal/connectors/engine/bundle.go#L31",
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
        index: 11575usize,
        id: "a957ab3d6e529a42",
        pattern: "^[a-zA-Z][a-zA-Z0-9_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/code-generator/cmd/validation-gen/validators/mode.go",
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
        index: 7149usize,
        id: "ae223e9c8e2fa25d",
        pattern: "\\A[a-zA-Z0-9][a-zA-Z0-9.~+_-]*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/debian/metadata.go",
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
        index: 16312usize,
        id: "af1af04bc5dec74f",
        pattern: "^[a-z0-9][a-z0-9_-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DSamuelHodge/neo/blob/306c0291dd477d48193e800376185a0706c0ab13/internal/phase/phase.go#L20",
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
        index: 16177usize,
        id: "bf8b29b2c01df552",
        pattern: "^[A-Z][a-zA-Z0-9_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/anomalyco/sst/blob/a0bd20f762883e72a35caccb4896c42ce5b3f707/cmd/sst/secret.go#L365",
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
        index: 7158usize,
        id: "c7b3f44256292246",
        pattern: "\\A[a-zA-Z_][a-zA-Z0-9_]*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/pub/metadata.go",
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
        index: 15883usize,
        id: "dd2ecbbbb4bf3e8d",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9._-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/the-Drunken-coder/Atlas-Modernization/blob/d9a6e6cf005c21500d8a58088096ae6e768430ca/services/core/internal/actions/validation.go#L23",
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
        index: 11521usize,
        id: "e8149c34967b3cd3",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9._\\- ]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/internal/skills/discovery/discovery.go",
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
        index: 11541usize,
        id: "fc76844d9eeec32e",
        pattern: "^[a-zA-Z0-9_][-.a-zA-Z0-9_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/internal/codespaces/rpc/invoker.go",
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
        index: 7156usize,
        id: "0ba3a523c869ff00",
        pattern: "\\A[a-zA-Z][a-zA-Z0-9\\.]*[a-zA-Z0-9]\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/cran/metadata.go",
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
        index: 11572usize,
        id: "9336c567bfd2e8f0",
        pattern: "^[a-zA-Z][a-zA-Z0-9\\-]*[a-zA-Z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/service/frontend/nexus_endpoint_client.go",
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
        index: 15923usize,
        id: "343370d0535f475a",
        pattern: "^[|>][0-9]*[+-]?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vtmocanu/uzi/blob/303ff68dfd708a66a5416d6400da6542b9410b51/api/internal/agentsource/parser.go#L134",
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
        index: 11607usize,
        id: "1be6cbc5df569986",
        pattern: "^[a-zA-Z_][a-zA-Z0-9_-]*:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/bisync/bilib/files.go",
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
        index: 11460usize,
        id: "e8b4a26f102f9148",
        pattern: "^[a-z0-9]([a-z0-9\\-]){0,61}[a-z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fluxcd/flux2/blob/da2d22d3690191a315822612085f424e4133b06a/cmd/flux/create.go",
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
        index: 15927usize,
        id: "076576d0d3ea7e91",
        pattern: "^[a-z0-9][a-z0-9._-]{0,127}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/crewship-ai/crewship/blob/f43559437ff728930617833c39f72b650063756b/internal/orchestrator/skills_writer.go#L22",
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
        index: 16336usize,
        id: "26cdf96050d0bddb",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._+-]{0,63}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/intentdriven/abcd/blob/e6efe28f475fa8f78c651bb9f3166fd4e2f8cd22/internal/core/update/update.go#L171",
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
        index: 7148usize,
        id: "2a28b45e01d8d496",
        pattern: "\\A[a-zA-Z0-9][a-zA-Z0-9-_]{0,99}\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/swift/swift.go",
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
        index: 16057usize,
        id: "7b0efe7083886a12",
        pattern: "^[a-z][a-z0-9_.-]{0,63}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/moyro/blob/e62585afaa1cc76ba2fe58e8be6bbcfef605d556/server/internal/settings/settings.go#L22",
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
        index: 16579usize,
        id: "894c4180e71b4b35",
        pattern: "^[A-Za-z_][A-Za-z0-9_]{0,31}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/swornagent/sworn/blob/c2dbbcfb06dd05cb9438913670d53b2bc5d387c5/internal/driver/http.go#L41",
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
        index: 11560usize,
        id: "8b19993b9626e23c",
        pattern: "^[a-zA-Z][0-9a-zA-Z_]{0,62}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/cmd/mdatagen/internal/metadata.go",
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
        index: 7147usize,
        id: "8b547f9e8d8ef8fe",
        pattern: "\\A[a-zA-Z0-9][a-zA-Z0-9-]{0,38}\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/swift/swift.go",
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
        index: 7152usize,
        id: "8df22c2319ccb625",
        pattern: "\\A[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/container/container.go",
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
        index: 16359usize,
        id: "ae8463625f226c9f",
        pattern: "^[a-z0-9][a-z0-9-]{0,30}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/crabbox/blob/44cdd7f706bb9bdf5eec09ce99075d063a8ab4d1/internal/providers/machine0/backend_test.go#L1550",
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
        index: 16124usize,
        id: "c6c9fbf2743f87ee",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ehrlich-b/wingthing/blob/4ce3c12dffd0f86f0bdd00f2b957401cbe678317/internal/promptmgr/store.go#L22",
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
        index: 7155usize,
        id: "fe69ac6474dd7bb5",
        pattern: "\\A[a-zA-Z][a-zA-Z0-9-_]{0,63}\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/cargo/parser.go",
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
        index: 16182usize,
        id: "f7ea85a4ad52db5c",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9-]{0,13}[a-zA-Z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/qumulo/validate/file_system_name.go#L13",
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
        index: 11582usize,
        id: "de0250c5e72c341c",
        pattern: "^[a-zA-Z]\\:\\\\?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/cmount/mountpoint_windows.go",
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
        index: 11043usize,
        id: "8dfd7875beca2c70",
        pattern: "^[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/code-generator/cmd/client-gen/types/helpers.go",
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
        index: 11173usize,
        id: "00c5788e0e73dee4",
        pattern: "^[A-Za-z0-9-_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/extension/extension.go",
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
        index: 11477usize,
        id: "02afb360ac39a87b",
        pattern: "^[a-z0-9_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/registry.go",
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
        index: 11491usize,
        id: "06440fa9411f209d",
        pattern: "^[a-zA-Z0-9-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/restic/restic/blob/a80be1478a4c537f8396e0db2b05120aa78f11e0/internal/backend/b2/config.go",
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
    fn setup_rust_866a6435a1eaa8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866A6435A1EAA8AB,
        GROUP_NAME,
        "count_rust_a_za_z_0_866a6435a1eaa8ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866a6435a1eaa8ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866a6435a1eaa8ab)]
    fn rust_866a6435a1eaa8ab(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866a6435a1eaa8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866a6435a1eaa8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866A6435A1EAA8AB,
        GROUP_NAME,
        "count_rust_a_za_z_0_866a6435a1eaa8ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866a6435a1eaa8ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866a6435a1eaa8ab)]
    fn reference_866a6435a1eaa8ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866a6435a1eaa8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a8a314305929133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A8A314305929133,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9a8a314305929133"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a8a314305929133)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a8a314305929133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a8a314305929133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a8a314305929133)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a8a314305929133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a8a314305929133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a8a314305929133)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a8a314305929133)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a8a314305929133)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a8a314305929133)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a8a314305929133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a8a314305929133)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a8a314305929133)]
    fn rust_9a8a314305929133(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a8a314305929133"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a8a314305929133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A8A314305929133,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9a8a314305929133"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a8a314305929133)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a8a314305929133)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a8a314305929133)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a8a314305929133)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a8a314305929133)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a8a314305929133)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a8a314305929133)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a8a314305929133)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a8a314305929133)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a8a314305929133)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a8a314305929133)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a8a314305929133)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a8a314305929133)]
    fn reference_9a8a314305929133(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a8a314305929133"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a957ab3d6e529a42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A957AB3D6E529A42,
        GROUP_NAME,
        "count_rust_a_za_z_a_a957ab3d6e529a42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a957ab3d6e529a42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a957ab3d6e529a42)]
    fn rust_a957ab3d6e529a42(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a957ab3d6e529a42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a957ab3d6e529a42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A957AB3D6E529A42,
        GROUP_NAME,
        "count_rust_a_za_z_a_a957ab3d6e529a42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a957ab3d6e529a42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a957ab3d6e529a42)]
    fn reference_a957ab3d6e529a42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a957ab3d6e529a42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae223e9c8e2fa25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE223E9C8E2FA25D,
        GROUP_NAME,
        "count_rust_a_a_za_z0_ae223e9c8e2fa25d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae223e9c8e2fa25d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae223e9c8e2fa25d)]
    fn rust_ae223e9c8e2fa25d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae223e9c8e2fa25d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae223e9c8e2fa25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE223E9C8E2FA25D,
        GROUP_NAME,
        "count_rust_a_a_za_z0_ae223e9c8e2fa25d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae223e9c8e2fa25d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae223e9c8e2fa25d)]
    fn reference_ae223e9c8e2fa25d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae223e9c8e2fa25d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af1af04bc5dec74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF1AF04BC5DEC74F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_af1af04bc5dec74f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af1af04bc5dec74f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af1af04bc5dec74f)]
    fn rust_af1af04bc5dec74f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af1af04bc5dec74f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af1af04bc5dec74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF1AF04BC5DEC74F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_af1af04bc5dec74f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af1af04bc5dec74f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af1af04bc5dec74f)]
    fn reference_af1af04bc5dec74f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af1af04bc5dec74f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf8b29b2c01df552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF8B29B2C01DF552,
        GROUP_NAME,
        "count_rust_a_z_a_za_bf8b29b2c01df552"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf8b29b2c01df552)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf8b29b2c01df552)]
    fn rust_bf8b29b2c01df552(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf8b29b2c01df552"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf8b29b2c01df552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF8B29B2C01DF552,
        GROUP_NAME,
        "count_rust_a_z_a_za_bf8b29b2c01df552"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf8b29b2c01df552)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf8b29b2c01df552)]
    fn reference_bf8b29b2c01df552(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf8b29b2c01df552"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7b3f44256292246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7B3F44256292246,
        GROUP_NAME,
        "count_rust_a_a_za_z_c7b3f44256292246"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7b3f44256292246)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7b3f44256292246)]
    fn rust_c7b3f44256292246(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7b3f44256292246"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7b3f44256292246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7B3F44256292246,
        GROUP_NAME,
        "count_rust_a_a_za_z_c7b3f44256292246"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7b3f44256292246)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7b3f44256292246)]
    fn reference_c7b3f44256292246(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7b3f44256292246"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd2ecbbbb4bf3e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD2ECBBBB4BF3E8D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dd2ecbbbb4bf3e8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd2ecbbbb4bf3e8d)]
    fn rust_dd2ecbbbb4bf3e8d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd2ecbbbb4bf3e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd2ecbbbb4bf3e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD2ECBBBB4BF3E8D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dd2ecbbbb4bf3e8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd2ecbbbb4bf3e8d)]
    fn reference_dd2ecbbbb4bf3e8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd2ecbbbb4bf3e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8149c34967b3cd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8149C34967B3CD3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e8149c34967b3cd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8149c34967b3cd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8149c34967b3cd3)]
    fn rust_e8149c34967b3cd3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8149c34967b3cd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8149c34967b3cd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8149C34967B3CD3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e8149c34967b3cd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8149c34967b3cd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8149c34967b3cd3)]
    fn reference_e8149c34967b3cd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8149c34967b3cd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc76844d9eeec32e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC76844D9EEEC32E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fc76844d9eeec32e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc76844d9eeec32e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc76844d9eeec32e)]
    fn rust_fc76844d9eeec32e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc76844d9eeec32e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc76844d9eeec32e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC76844D9EEEC32E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fc76844d9eeec32e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc76844d9eeec32e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc76844d9eeec32e)]
    fn reference_fc76844d9eeec32e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc76844d9eeec32e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ba3a523c869ff00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BA3A523C869FF00,
        GROUP_NAME,
        "count_rust_a_a_za_z_0ba3a523c869ff00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ba3a523c869ff00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ba3a523c869ff00)]
    fn rust_0ba3a523c869ff00(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ba3a523c869ff00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ba3a523c869ff00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BA3A523C869FF00,
        GROUP_NAME,
        "count_rust_a_a_za_z_0ba3a523c869ff00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ba3a523c869ff00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ba3a523c869ff00)]
    fn reference_0ba3a523c869ff00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ba3a523c869ff00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9336c567bfd2e8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9336C567BFD2E8F0,
        GROUP_NAME,
        "count_rust_a_za_z_a_9336c567bfd2e8f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9336c567bfd2e8f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9336c567bfd2e8f0)]
    fn rust_9336c567bfd2e8f0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9336c567bfd2e8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9336c567bfd2e8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9336C567BFD2E8F0,
        GROUP_NAME,
        "count_rust_a_za_z_a_9336c567bfd2e8f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9336c567bfd2e8f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9336c567bfd2e8f0)]
    fn reference_9336c567bfd2e8f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9336c567bfd2e8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343370d0535f475a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_343370D0535F475A, GROUP_NAME, "count_rust_0_9_343370d0535f475a")]
    #[bench::empty(args = (0usize), setup = setup_rust_343370d0535f475a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343370d0535f475a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343370d0535f475a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343370d0535f475a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343370d0535f475a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343370d0535f475a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343370d0535f475a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343370d0535f475a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343370d0535f475a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343370d0535f475a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343370d0535f475a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343370d0535f475a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343370d0535f475a)]
    fn rust_343370d0535f475a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343370d0535f475a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343370d0535f475a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343370D0535F475A,
        GROUP_NAME,
        "count_rust_0_9_343370d0535f475a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343370d0535f475a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343370d0535f475a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343370d0535f475a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343370d0535f475a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343370d0535f475a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343370d0535f475a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343370d0535f475a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343370d0535f475a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343370d0535f475a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343370d0535f475a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343370d0535f475a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343370d0535f475a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343370d0535f475a)]
    fn reference_343370d0535f475a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343370d0535f475a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1be6cbc5df569986(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BE6CBC5DF569986,
        GROUP_NAME,
        "count_rust_a_za_z_a_1be6cbc5df569986"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1be6cbc5df569986)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1be6cbc5df569986)]
    fn rust_1be6cbc5df569986(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1be6cbc5df569986"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1be6cbc5df569986(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BE6CBC5DF569986,
        GROUP_NAME,
        "count_rust_a_za_z_a_1be6cbc5df569986"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1be6cbc5df569986)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1be6cbc5df569986)]
    fn reference_1be6cbc5df569986(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1be6cbc5df569986"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8b4a26f102f9148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8B4A26F102F9148,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e8b4a26f102f9148"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8b4a26f102f9148)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8b4a26f102f9148)]
    fn rust_e8b4a26f102f9148(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8b4a26f102f9148"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8b4a26f102f9148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8B4A26F102F9148,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e8b4a26f102f9148"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8b4a26f102f9148)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8b4a26f102f9148)]
    fn reference_e8b4a26f102f9148(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8b4a26f102f9148"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_076576d0d3ea7e91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_076576D0D3EA7E91,
        GROUP_NAME,
        "count_rust_a_z0_9_a_076576d0d3ea7e91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_076576d0d3ea7e91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_076576d0d3ea7e91)]
    fn rust_076576d0d3ea7e91(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_076576d0d3ea7e91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_076576d0d3ea7e91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_076576D0D3EA7E91,
        GROUP_NAME,
        "count_rust_a_z0_9_a_076576d0d3ea7e91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_076576d0d3ea7e91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_076576d0d3ea7e91)]
    fn reference_076576d0d3ea7e91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_076576d0d3ea7e91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26cdf96050d0bddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26CDF96050D0BDDB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_26cdf96050d0bddb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26cdf96050d0bddb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26cdf96050d0bddb)]
    fn rust_26cdf96050d0bddb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26cdf96050d0bddb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26cdf96050d0bddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26CDF96050D0BDDB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_26cdf96050d0bddb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26cdf96050d0bddb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26cdf96050d0bddb)]
    fn reference_26cdf96050d0bddb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26cdf96050d0bddb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a28b45e01d8d496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A28B45E01D8D496,
        GROUP_NAME,
        "count_rust_a_a_za_z0_2a28b45e01d8d496"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a28b45e01d8d496)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a28b45e01d8d496)]
    fn rust_2a28b45e01d8d496(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a28b45e01d8d496"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a28b45e01d8d496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A28B45E01D8D496,
        GROUP_NAME,
        "count_rust_a_a_za_z0_2a28b45e01d8d496"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a28b45e01d8d496)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a28b45e01d8d496)]
    fn reference_2a28b45e01d8d496(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a28b45e01d8d496"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b0efe7083886a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B0EFE7083886A12,
        GROUP_NAME,
        "count_rust_a_z_a_z0_7b0efe7083886a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b0efe7083886a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b0efe7083886a12)]
    fn rust_7b0efe7083886a12(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b0efe7083886a12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b0efe7083886a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B0EFE7083886A12,
        GROUP_NAME,
        "count_rust_a_z_a_z0_7b0efe7083886a12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b0efe7083886a12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b0efe7083886a12)]
    fn reference_7b0efe7083886a12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b0efe7083886a12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_894c4180e71b4b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_894C4180E71B4B35,
        GROUP_NAME,
        "count_rust_a_za_z_a_894c4180e71b4b35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_894c4180e71b4b35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_894c4180e71b4b35)]
    fn rust_894c4180e71b4b35(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_894c4180e71b4b35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_894c4180e71b4b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_894C4180E71B4B35,
        GROUP_NAME,
        "count_rust_a_za_z_a_894c4180e71b4b35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_894c4180e71b4b35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_894c4180e71b4b35)]
    fn reference_894c4180e71b4b35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_894c4180e71b4b35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b19993b9626e23c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B19993B9626E23C,
        GROUP_NAME,
        "count_rust_a_za_z_0_8b19993b9626e23c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b19993b9626e23c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b19993b9626e23c)]
    fn rust_8b19993b9626e23c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b19993b9626e23c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b19993b9626e23c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B19993B9626E23C,
        GROUP_NAME,
        "count_rust_a_za_z_0_8b19993b9626e23c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b19993b9626e23c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b19993b9626e23c)]
    fn reference_8b19993b9626e23c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b19993b9626e23c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b547f9e8d8ef8fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B547F9E8D8EF8FE,
        GROUP_NAME,
        "count_rust_a_a_za_z0_8b547f9e8d8ef8fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b547f9e8d8ef8fe)]
    fn rust_8b547f9e8d8ef8fe(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b547f9e8d8ef8fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b547f9e8d8ef8fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B547F9E8D8EF8FE,
        GROUP_NAME,
        "count_rust_a_a_za_z0_8b547f9e8d8ef8fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b547f9e8d8ef8fe)]
    fn reference_8b547f9e8d8ef8fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b547f9e8d8ef8fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8df22c2319ccb625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DF22C2319CCB625,
        GROUP_NAME,
        "count_rust_a_a_za_z0_8df22c2319ccb625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8df22c2319ccb625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8df22c2319ccb625)]
    fn rust_8df22c2319ccb625(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8df22c2319ccb625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8df22c2319ccb625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DF22C2319CCB625,
        GROUP_NAME,
        "count_rust_a_a_za_z0_8df22c2319ccb625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8df22c2319ccb625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8df22c2319ccb625)]
    fn reference_8df22c2319ccb625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8df22c2319ccb625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae8463625f226c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE8463625F226C9F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ae8463625f226c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae8463625f226c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae8463625f226c9f)]
    fn rust_ae8463625f226c9f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae8463625f226c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae8463625f226c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE8463625F226C9F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ae8463625f226c9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae8463625f226c9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae8463625f226c9f)]
    fn reference_ae8463625f226c9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae8463625f226c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6c9fbf2743f87ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6C9FBF2743F87EE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c6c9fbf2743f87ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6c9fbf2743f87ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6c9fbf2743f87ee)]
    fn rust_c6c9fbf2743f87ee(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6c9fbf2743f87ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6c9fbf2743f87ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6C9FBF2743F87EE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c6c9fbf2743f87ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6c9fbf2743f87ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6c9fbf2743f87ee)]
    fn reference_c6c9fbf2743f87ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6c9fbf2743f87ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe69ac6474dd7bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE69AC6474DD7BB5,
        GROUP_NAME,
        "count_rust_a_a_za_z_fe69ac6474dd7bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe69ac6474dd7bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe69ac6474dd7bb5)]
    fn rust_fe69ac6474dd7bb5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe69ac6474dd7bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe69ac6474dd7bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE69AC6474DD7BB5,
        GROUP_NAME,
        "count_rust_a_a_za_z_fe69ac6474dd7bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe69ac6474dd7bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe69ac6474dd7bb5)]
    fn reference_fe69ac6474dd7bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe69ac6474dd7bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7ea85a4ad52db5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7EA85A4AD52DB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f7ea85a4ad52db5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7ea85a4ad52db5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7ea85a4ad52db5c)]
    fn rust_f7ea85a4ad52db5c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7ea85a4ad52db5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7ea85a4ad52db5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7EA85A4AD52DB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f7ea85a4ad52db5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7ea85a4ad52db5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7ea85a4ad52db5c)]
    fn reference_f7ea85a4ad52db5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7ea85a4ad52db5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de0250c5e72c341c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE0250C5E72C341C,
        GROUP_NAME,
        "count_rust_a_za_z_de0250c5e72c341c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de0250c5e72c341c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de0250c5e72c341c)]
    fn rust_de0250c5e72c341c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de0250c5e72c341c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de0250c5e72c341c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE0250C5E72C341C,
        GROUP_NAME,
        "count_rust_a_za_z_de0250c5e72c341c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de0250c5e72c341c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de0250c5e72c341c)]
    fn reference_de0250c5e72c341c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de0250c5e72c341c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dfd7875beca2c70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8DFD7875BECA2C70, GROUP_NAME, "count_rust_0_9_8dfd7875beca2c70")]
    #[bench::empty(args = (0usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dfd7875beca2c70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dfd7875beca2c70)]
    fn rust_8dfd7875beca2c70(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dfd7875beca2c70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dfd7875beca2c70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DFD7875BECA2C70,
        GROUP_NAME,
        "count_rust_0_9_8dfd7875beca2c70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dfd7875beca2c70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dfd7875beca2c70)]
    fn reference_8dfd7875beca2c70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dfd7875beca2c70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00c5788e0e73dee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00C5788E0E73DEE4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_00c5788e0e73dee4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00c5788e0e73dee4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00c5788e0e73dee4)]
    fn rust_00c5788e0e73dee4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00c5788e0e73dee4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00c5788e0e73dee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00C5788E0E73DEE4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_00c5788e0e73dee4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00c5788e0e73dee4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00c5788e0e73dee4)]
    fn reference_00c5788e0e73dee4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00c5788e0e73dee4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02afb360ac39a87b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02AFB360AC39A87B,
        GROUP_NAME,
        "count_rust_a_z0_9_02afb360ac39a87b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02afb360ac39a87b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02afb360ac39a87b)]
    fn rust_02afb360ac39a87b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02afb360ac39a87b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02afb360ac39a87b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02AFB360AC39A87B,
        GROUP_NAME,
        "count_rust_a_z0_9_02afb360ac39a87b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02afb360ac39a87b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02afb360ac39a87b)]
    fn reference_02afb360ac39a87b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02afb360ac39a87b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06440fa9411f209d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06440FA9411F209D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_06440fa9411f209d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06440fa9411f209d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06440fa9411f209d)]
    fn rust_06440fa9411f209d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06440fa9411f209d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06440fa9411f209d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06440FA9411F209D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_06440fa9411f209d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06440fa9411f209d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06440fa9411f209d)]
    fn reference_06440fa9411f209d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06440fa9411f209d"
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
                criterion::BenchmarkId::new(RUST_866A6435A1EAA8AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866a6435a1eaa8ab(regime);
                    bencher.iter(|| rust_866a6435a1eaa8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866A6435A1EAA8AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866a6435a1eaa8ab(regime);
                    bencher.iter(|| reference_866a6435a1eaa8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A8A314305929133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a8a314305929133(regime);
                    bencher.iter(|| rust_9a8a314305929133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A8A314305929133.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a8a314305929133(regime);
                    bencher.iter(|| reference_9a8a314305929133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A957AB3D6E529A42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a957ab3d6e529a42(regime);
                    bencher.iter(|| rust_a957ab3d6e529a42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A957AB3D6E529A42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a957ab3d6e529a42(regime);
                    bencher.iter(|| reference_a957ab3d6e529a42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE223E9C8E2FA25D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae223e9c8e2fa25d(regime);
                    bencher.iter(|| rust_ae223e9c8e2fa25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE223E9C8E2FA25D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae223e9c8e2fa25d(regime);
                    bencher.iter(|| reference_ae223e9c8e2fa25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF1AF04BC5DEC74F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af1af04bc5dec74f(regime);
                    bencher.iter(|| rust_af1af04bc5dec74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF1AF04BC5DEC74F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af1af04bc5dec74f(regime);
                    bencher.iter(|| reference_af1af04bc5dec74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF8B29B2C01DF552.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf8b29b2c01df552(regime);
                    bencher.iter(|| rust_bf8b29b2c01df552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF8B29B2C01DF552.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf8b29b2c01df552(regime);
                    bencher.iter(|| reference_bf8b29b2c01df552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7B3F44256292246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7b3f44256292246(regime);
                    bencher.iter(|| rust_c7b3f44256292246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7B3F44256292246.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7b3f44256292246(regime);
                    bencher.iter(|| reference_c7b3f44256292246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD2ECBBBB4BF3E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd2ecbbbb4bf3e8d(regime);
                    bencher.iter(|| rust_dd2ecbbbb4bf3e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD2ECBBBB4BF3E8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd2ecbbbb4bf3e8d(regime);
                    bencher.iter(|| reference_dd2ecbbbb4bf3e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8149C34967B3CD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8149c34967b3cd3(regime);
                    bencher.iter(|| rust_e8149c34967b3cd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8149C34967B3CD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8149c34967b3cd3(regime);
                    bencher.iter(|| reference_e8149c34967b3cd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC76844D9EEEC32E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc76844d9eeec32e(regime);
                    bencher.iter(|| rust_fc76844d9eeec32e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC76844D9EEEC32E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc76844d9eeec32e(regime);
                    bencher.iter(|| reference_fc76844d9eeec32e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BA3A523C869FF00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ba3a523c869ff00(regime);
                    bencher.iter(|| rust_0ba3a523c869ff00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BA3A523C869FF00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ba3a523c869ff00(regime);
                    bencher.iter(|| reference_0ba3a523c869ff00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9336C567BFD2E8F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9336c567bfd2e8f0(regime);
                    bencher.iter(|| rust_9336c567bfd2e8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9336C567BFD2E8F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9336c567bfd2e8f0(regime);
                    bencher.iter(|| reference_9336c567bfd2e8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343370D0535F475A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343370d0535f475a(regime);
                    bencher.iter(|| rust_343370d0535f475a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343370D0535F475A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343370d0535f475a(regime);
                    bencher.iter(|| reference_343370d0535f475a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BE6CBC5DF569986.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1be6cbc5df569986(regime);
                    bencher.iter(|| rust_1be6cbc5df569986(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BE6CBC5DF569986.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1be6cbc5df569986(regime);
                    bencher.iter(|| reference_1be6cbc5df569986(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8B4A26F102F9148.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8b4a26f102f9148(regime);
                    bencher.iter(|| rust_e8b4a26f102f9148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8B4A26F102F9148.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8b4a26f102f9148(regime);
                    bencher.iter(|| reference_e8b4a26f102f9148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_076576D0D3EA7E91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_076576d0d3ea7e91(regime);
                    bencher.iter(|| rust_076576d0d3ea7e91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_076576D0D3EA7E91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_076576d0d3ea7e91(regime);
                    bencher.iter(|| reference_076576d0d3ea7e91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26CDF96050D0BDDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26cdf96050d0bddb(regime);
                    bencher.iter(|| rust_26cdf96050d0bddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26CDF96050D0BDDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26cdf96050d0bddb(regime);
                    bencher.iter(|| reference_26cdf96050d0bddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A28B45E01D8D496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a28b45e01d8d496(regime);
                    bencher.iter(|| rust_2a28b45e01d8d496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A28B45E01D8D496.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a28b45e01d8d496(regime);
                    bencher.iter(|| reference_2a28b45e01d8d496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B0EFE7083886A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b0efe7083886a12(regime);
                    bencher.iter(|| rust_7b0efe7083886a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B0EFE7083886A12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b0efe7083886a12(regime);
                    bencher.iter(|| reference_7b0efe7083886a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_894C4180E71B4B35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_894c4180e71b4b35(regime);
                    bencher.iter(|| rust_894c4180e71b4b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_894C4180E71B4B35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_894c4180e71b4b35(regime);
                    bencher.iter(|| reference_894c4180e71b4b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B19993B9626E23C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b19993b9626e23c(regime);
                    bencher.iter(|| rust_8b19993b9626e23c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B19993B9626E23C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b19993b9626e23c(regime);
                    bencher.iter(|| reference_8b19993b9626e23c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B547F9E8D8EF8FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b547f9e8d8ef8fe(regime);
                    bencher.iter(|| rust_8b547f9e8d8ef8fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B547F9E8D8EF8FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b547f9e8d8ef8fe(regime);
                    bencher.iter(|| reference_8b547f9e8d8ef8fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DF22C2319CCB625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8df22c2319ccb625(regime);
                    bencher.iter(|| rust_8df22c2319ccb625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DF22C2319CCB625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8df22c2319ccb625(regime);
                    bencher.iter(|| reference_8df22c2319ccb625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE8463625F226C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae8463625f226c9f(regime);
                    bencher.iter(|| rust_ae8463625f226c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE8463625F226C9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae8463625f226c9f(regime);
                    bencher.iter(|| reference_ae8463625f226c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6C9FBF2743F87EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6c9fbf2743f87ee(regime);
                    bencher.iter(|| rust_c6c9fbf2743f87ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6C9FBF2743F87EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6c9fbf2743f87ee(regime);
                    bencher.iter(|| reference_c6c9fbf2743f87ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE69AC6474DD7BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe69ac6474dd7bb5(regime);
                    bencher.iter(|| rust_fe69ac6474dd7bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE69AC6474DD7BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe69ac6474dd7bb5(regime);
                    bencher.iter(|| reference_fe69ac6474dd7bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7EA85A4AD52DB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7ea85a4ad52db5c(regime);
                    bencher.iter(|| rust_f7ea85a4ad52db5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7EA85A4AD52DB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7ea85a4ad52db5c(regime);
                    bencher.iter(|| reference_f7ea85a4ad52db5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE0250C5E72C341C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de0250c5e72c341c(regime);
                    bencher.iter(|| rust_de0250c5e72c341c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE0250C5E72C341C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de0250c5e72c341c(regime);
                    bencher.iter(|| reference_de0250c5e72c341c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DFD7875BECA2C70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dfd7875beca2c70(regime);
                    bencher.iter(|| rust_8dfd7875beca2c70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DFD7875BECA2C70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dfd7875beca2c70(regime);
                    bencher.iter(|| reference_8dfd7875beca2c70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00C5788E0E73DEE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00c5788e0e73dee4(regime);
                    bencher.iter(|| rust_00c5788e0e73dee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00C5788E0E73DEE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00c5788e0e73dee4(regime);
                    bencher.iter(|| reference_00c5788e0e73dee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02AFB360AC39A87B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02afb360ac39a87b(regime);
                    bencher.iter(|| rust_02afb360ac39a87b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02AFB360AC39A87B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02afb360ac39a87b(regime);
                    bencher.iter(|| reference_02afb360ac39a87b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06440FA9411F209D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06440fa9411f209d(regime);
                    bencher.iter(|| rust_06440fa9411f209d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06440FA9411F209D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06440fa9411f209d(regime);
                    bencher.iter(|| reference_06440fa9411f209d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_866A6435A1EAA8AB , REFERENCE_866A6435A1EAA8AB , RUST_9A8A314305929133 , REFERENCE_9A8A314305929133 , RUST_A957AB3D6E529A42 , REFERENCE_A957AB3D6E529A42 , RUST_AE223E9C8E2FA25D , REFERENCE_AE223E9C8E2FA25D , RUST_AF1AF04BC5DEC74F , REFERENCE_AF1AF04BC5DEC74F , RUST_BF8B29B2C01DF552 , REFERENCE_BF8B29B2C01DF552 , RUST_C7B3F44256292246 , REFERENCE_C7B3F44256292246 , RUST_DD2ECBBBB4BF3E8D , REFERENCE_DD2ECBBBB4BF3E8D , RUST_E8149C34967B3CD3 , REFERENCE_E8149C34967B3CD3 , RUST_FC76844D9EEEC32E , REFERENCE_FC76844D9EEEC32E , RUST_0BA3A523C869FF00 , REFERENCE_0BA3A523C869FF00 , RUST_9336C567BFD2E8F0 , REFERENCE_9336C567BFD2E8F0 , RUST_343370D0535F475A , REFERENCE_343370D0535F475A , RUST_1BE6CBC5DF569986 , REFERENCE_1BE6CBC5DF569986 , RUST_E8B4A26F102F9148 , REFERENCE_E8B4A26F102F9148 , RUST_076576D0D3EA7E91 , REFERENCE_076576D0D3EA7E91 , RUST_26CDF96050D0BDDB , REFERENCE_26CDF96050D0BDDB , RUST_2A28B45E01D8D496 , REFERENCE_2A28B45E01D8D496 , RUST_7B0EFE7083886A12 , REFERENCE_7B0EFE7083886A12 , RUST_894C4180E71B4B35 , REFERENCE_894C4180E71B4B35 , RUST_8B19993B9626E23C , REFERENCE_8B19993B9626E23C , RUST_8B547F9E8D8EF8FE , REFERENCE_8B547F9E8D8EF8FE , RUST_8DF22C2319CCB625 , REFERENCE_8DF22C2319CCB625 , RUST_AE8463625F226C9F , REFERENCE_AE8463625F226C9F , RUST_C6C9FBF2743F87EE , REFERENCE_C6C9FBF2743F87EE , RUST_FE69AC6474DD7BB5 , REFERENCE_FE69AC6474DD7BB5 , RUST_F7EA85A4AD52DB5C , REFERENCE_F7EA85A4AD52DB5C , RUST_DE0250C5E72C341C , REFERENCE_DE0250C5E72C341C , RUST_8DFD7875BECA2C70 , REFERENCE_8DFD7875BECA2C70 , RUST_00C5788E0E73DEE4 , REFERENCE_00C5788E0E73DEE4 , RUST_02AFB360AC39A87B , REFERENCE_02AFB360AC39A87B , RUST_06440FA9411F209D , REFERENCE_06440FA9411F209D] , } , } ,);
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
