//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_ascii_000";
regexity::regex!(
    Native0,
    "(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([a-zA-Z]+)(([0-9]+)(x([0-9]+))?)?", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([a-zA-Z]+)(([0-9]+)(x([0-9]+))?)?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[\"'](/ui/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*)[\"']",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[\"'](/ui/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*)[\"']",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "[A-Za-z_][A-Za-z0-9_]*(?:\\.[A-Za-z_][A-Za-z0-9_]*)*",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "[A-Za-z_][A-Za-z0-9_]*(?:\\.[A-Za-z_][A-Za-z0-9_]*)*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "[A-Za-z0-9_.\\-]+(?:/[A-Za-z0-9_.\\-]+)+",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "[A-Za-z0-9_.\\-]+(?:/[A-Za-z0-9_.\\-]+)+",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "`([A-Za-z_.][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_.*-]*)*)`",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "`([A-Za-z_.][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_.*-]*)*)`",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\x1B\\[([0-9]{1,3}(;[0-9]{1,3})*)?[mGK]",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\x1B\\[([0-9]{1,3}(;[0-9]{1,3})*)?[mGK]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "https?://pan\\.baidu\\.com/s/[0-9a-zA-Z_\\-]{10,}(?:\\?pwd=[0-9a-zA-Z]+)?",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "https?://pan\\.baidu\\.com/s/[0-9a-zA-Z_\\-]{10,}(?:\\?pwd=[0-9a-zA-Z]+)?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\\.[0-9]+)?(?::[0-9]+(?:\\.[0-9]+)?)+|[0-9]+(?:\\.[0-9]+)?(?:/[0-9]+(?:\\.[0-9]+)?)+|(?:[0-9]+(?:\\.[0-9]+)?|\\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\\.[0-9]+)?(?::[0-9]+(?:\\.[0-9]+)?)+|[0-9]+(?:\\.[0-9]+)?(?:/[0-9]+(?:\\.[0-9]+)?)+|(?:[0-9]+(?:\\.[0-9]+)?|\\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
static ENTRIES: [support::Entry; 11usize] = [
    support::Entry {
        local: 0usize,
        index: 584usize,
        id: "017e5fd26e49d14b",
        pattern: "(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/cert/cert.go",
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
        index: 2553usize,
        id: "a0421b3c28595781",
        pattern: "([a-zA-Z]+)(([0-9]+)(x([0-9]+))?)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/abi/type.go",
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
        index: 16725usize,
        id: "17dcb9b797e82f97",
        pattern: "[\"'](/ui/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*)[\"']",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kanilmari/filterest/blob/67377fde4dd9e6dc2cab2cd328b29f29edb443d3/backend/core_components/router/ui_permission_route_saver_test.go#L274",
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
        index: 16554usize,
        id: "1903e1dfed7ec64b",
        pattern: "[A-Za-z_][A-Za-z0-9_]*(?:\\.[A-Za-z_][A-Za-z0-9_]*)*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/modu-ai/moai-adk/blob/48239c7dc7428c8751a04f6321887c2d36123884/internal/hook/security/prefilter.go#L362",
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
        index: 16573usize,
        id: "70658ec18e4c0717",
        pattern: "[A-Za-z0-9_.\\-]+(?:/[A-Za-z0-9_.\\-]+)+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/umbrella/ground.go#L30",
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
        index: 15891usize,
        id: "fbb0e012c98adec6",
        pattern: "(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gardener/gardener/blob/1ed15711c68a58b33254cb120544857becc304e4/extensions/pkg/terraformer/errors.go#L15",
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
        index: 13870usize,
        id: "befa0c46005986c8",
        pattern: "v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/kustomize/kustomize.go",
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
        index: 16625usize,
        id: "49203c90b8ed8de4",
        pattern: "`([A-Za-z_.][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_.*-]*)*)`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/WonderForgeLabs/gooey/blob/a257fc9f7a42a383c847e1fddc3b7e8c50964508/reviewprompt_test.go#L53",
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
        index: 15669usize,
        id: "47023f53534c5ea0",
        pattern: "\\x1B\\[([0-9]{1,3}(;[0-9]{1,3})*)?[mGK]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jesseduffield/lazygit/blob/c300c319f954d740b67ed8db4d44ea18551ff231/pkg/utils/color.go#L27",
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
        index: 16396usize,
        id: "1fc793ec55f0dcc9",
        pattern: "https?://pan\\.baidu\\.com/s/[0-9a-zA-Z_\\-]{10,}(?:\\?pwd=[0-9a-zA-Z]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fish2018/pansou/blob/7f7991654adbf72a9652b9a4fd92a4a6c5d4df3c/plugin/xinjuc/xinjuc.go#L22",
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
        index: 15619usize,
        id: "6c25201d52905e8e",
        pattern: "(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\\.[0-9]+)?(?::[0-9]+(?:\\.[0-9]+)?)+|[0-9]+(?:\\.[0-9]+)?(?:/[0-9]+(?:\\.[0-9]+)?)+|(?:[0-9]+(?:\\.[0-9]+)?|\\.[0-9]+)[eE][+-]?[0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L20",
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
];
mod measurements {
    use super::*;
    fn setup_rust_017e5fd26e49d14b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_017E5FD26E49D14B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_017e5fd26e49d14b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_017e5fd26e49d14b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_017e5fd26e49d14b)]
    fn rust_017e5fd26e49d14b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_017e5fd26e49d14b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_017e5fd26e49d14b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_017E5FD26E49D14B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_017e5fd26e49d14b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_017e5fd26e49d14b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_017e5fd26e49d14b)]
    fn reference_017e5fd26e49d14b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_017e5fd26e49d14b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0421b3c28595781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0421B3C28595781,
        GROUP_NAME,
        "count_rust_a_za_z_0_a0421b3c28595781"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0421b3c28595781)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0421b3c28595781)]
    fn rust_a0421b3c28595781(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0421b3c28595781"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0421b3c28595781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0421B3C28595781,
        GROUP_NAME,
        "count_rust_a_za_z_0_a0421b3c28595781"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0421b3c28595781)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0421b3c28595781)]
    fn reference_a0421b3c28595781(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0421b3c28595781"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17dcb9b797e82f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17DCB9B797E82F97,
        GROUP_NAME,
        "count_rust_ui_a_za_z0_17dcb9b797e82f97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17dcb9b797e82f97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17dcb9b797e82f97)]
    fn rust_17dcb9b797e82f97(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17dcb9b797e82f97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17dcb9b797e82f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17DCB9B797E82F97,
        GROUP_NAME,
        "count_rust_ui_a_za_z0_17dcb9b797e82f97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17dcb9b797e82f97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17dcb9b797e82f97)]
    fn reference_17dcb9b797e82f97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17dcb9b797e82f97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1903e1dfed7ec64b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1903E1DFED7EC64B,
        GROUP_NAME,
        "count_rust_a_za_z_a_1903e1dfed7ec64b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1903e1dfed7ec64b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1903e1dfed7ec64b)]
    fn rust_1903e1dfed7ec64b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1903e1dfed7ec64b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1903e1dfed7ec64b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1903E1DFED7EC64B,
        GROUP_NAME,
        "count_rust_a_za_z_a_1903e1dfed7ec64b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1903e1dfed7ec64b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1903e1dfed7ec64b)]
    fn reference_1903e1dfed7ec64b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1903e1dfed7ec64b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70658ec18e4c0717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70658EC18E4C0717,
        GROUP_NAME,
        "count_rust_a_za_z0_9_70658ec18e4c0717"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70658ec18e4c0717)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70658ec18e4c0717)]
    fn rust_70658ec18e4c0717(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70658ec18e4c0717"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70658ec18e4c0717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70658EC18E4C0717,
        GROUP_NAME,
        "count_rust_a_za_z0_9_70658ec18e4c0717"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70658ec18e4c0717)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70658ec18e4c0717)]
    fn reference_70658ec18e4c0717(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70658ec18e4c0717"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbb0e012c98adec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBB0E012C98ADEC6,
        GROUP_NAME,
        "count_rust_i_0_9a_f_fbb0e012c98adec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbb0e012c98adec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbb0e012c98adec6)]
    fn rust_fbb0e012c98adec6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbb0e012c98adec6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbb0e012c98adec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBB0E012C98ADEC6,
        GROUP_NAME,
        "count_rust_i_0_9a_f_fbb0e012c98adec6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbb0e012c98adec6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbb0e012c98adec6)]
    fn reference_fbb0e012c98adec6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbb0e012c98adec6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_befa0c46005986c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEFA0C46005986C8,
        GROUP_NAME,
        "count_rust_v_0_9_0_befa0c46005986c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_befa0c46005986c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_befa0c46005986c8)]
    fn rust_befa0c46005986c8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_befa0c46005986c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_befa0c46005986c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEFA0C46005986C8,
        GROUP_NAME,
        "count_rust_v_0_9_0_befa0c46005986c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_befa0c46005986c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_befa0c46005986c8)]
    fn reference_befa0c46005986c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_befa0c46005986c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49203c90b8ed8de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49203C90B8ED8DE4,
        GROUP_NAME,
        "count_rust_a_za_z_a_49203c90b8ed8de4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49203c90b8ed8de4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49203c90b8ed8de4)]
    fn rust_49203c90b8ed8de4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49203c90b8ed8de4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49203c90b8ed8de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49203C90B8ED8DE4,
        GROUP_NAME,
        "count_rust_a_za_z_a_49203c90b8ed8de4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49203c90b8ed8de4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49203c90b8ed8de4)]
    fn reference_49203c90b8ed8de4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49203c90b8ed8de4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47023f53534c5ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47023F53534C5EA0,
        GROUP_NAME,
        "count_rust_x1b_0_9_1_47023f53534c5ea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47023f53534c5ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47023f53534c5ea0)]
    fn rust_47023f53534c5ea0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47023f53534c5ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47023f53534c5ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47023F53534C5EA0,
        GROUP_NAME,
        "count_rust_x1b_0_9_1_47023f53534c5ea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47023f53534c5ea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47023f53534c5ea0)]
    fn reference_47023f53534c5ea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47023f53534c5ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fc793ec55f0dcc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FC793EC55F0DCC9,
        GROUP_NAME,
        "count_rust_https_pan_baidu_com_1fc793ec55f0dcc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fc793ec55f0dcc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fc793ec55f0dcc9)]
    fn rust_1fc793ec55f0dcc9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fc793ec55f0dcc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fc793ec55f0dcc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FC793EC55F0DCC9,
        GROUP_NAME,
        "count_rust_https_pan_baidu_com_1fc793ec55f0dcc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fc793ec55f0dcc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fc793ec55f0dcc9)]
    fn reference_1fc793ec55f0dcc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fc793ec55f0dcc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c25201d52905e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C25201D52905E8E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_6c25201d52905e8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c25201d52905e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c25201d52905e8e)]
    fn rust_6c25201d52905e8e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c25201d52905e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c25201d52905e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C25201D52905E8E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_6c25201d52905e8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c25201d52905e8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c25201d52905e8e)]
    fn reference_6c25201d52905e8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c25201d52905e8e"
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
                criterion::BenchmarkId::new(RUST_017E5FD26E49D14B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_017e5fd26e49d14b(regime);
                    bencher.iter(|| rust_017e5fd26e49d14b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_017E5FD26E49D14B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_017e5fd26e49d14b(regime);
                    bencher.iter(|| reference_017e5fd26e49d14b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0421B3C28595781.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0421b3c28595781(regime);
                    bencher.iter(|| rust_a0421b3c28595781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0421B3C28595781.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0421b3c28595781(regime);
                    bencher.iter(|| reference_a0421b3c28595781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17DCB9B797E82F97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17dcb9b797e82f97(regime);
                    bencher.iter(|| rust_17dcb9b797e82f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17DCB9B797E82F97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17dcb9b797e82f97(regime);
                    bencher.iter(|| reference_17dcb9b797e82f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1903E1DFED7EC64B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1903e1dfed7ec64b(regime);
                    bencher.iter(|| rust_1903e1dfed7ec64b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1903E1DFED7EC64B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1903e1dfed7ec64b(regime);
                    bencher.iter(|| reference_1903e1dfed7ec64b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70658EC18E4C0717.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70658ec18e4c0717(regime);
                    bencher.iter(|| rust_70658ec18e4c0717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70658EC18E4C0717.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70658ec18e4c0717(regime);
                    bencher.iter(|| reference_70658ec18e4c0717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBB0E012C98ADEC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbb0e012c98adec6(regime);
                    bencher.iter(|| rust_fbb0e012c98adec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBB0E012C98ADEC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbb0e012c98adec6(regime);
                    bencher.iter(|| reference_fbb0e012c98adec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEFA0C46005986C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_befa0c46005986c8(regime);
                    bencher.iter(|| rust_befa0c46005986c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEFA0C46005986C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_befa0c46005986c8(regime);
                    bencher.iter(|| reference_befa0c46005986c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49203C90B8ED8DE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49203c90b8ed8de4(regime);
                    bencher.iter(|| rust_49203c90b8ed8de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49203C90B8ED8DE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49203c90b8ed8de4(regime);
                    bencher.iter(|| reference_49203c90b8ed8de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47023F53534C5EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47023f53534c5ea0(regime);
                    bencher.iter(|| rust_47023f53534c5ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47023F53534C5EA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47023f53534c5ea0(regime);
                    bencher.iter(|| reference_47023f53534c5ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FC793EC55F0DCC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fc793ec55f0dcc9(regime);
                    bencher.iter(|| rust_1fc793ec55f0dcc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FC793EC55F0DCC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fc793ec55f0dcc9(regime);
                    bencher.iter(|| reference_1fc793ec55f0dcc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C25201D52905E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c25201d52905e8e(regime);
                    bencher.iter(|| rust_6c25201d52905e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C25201D52905E8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c25201d52905e8e(regime);
                    bencher.iter(|| reference_6c25201d52905e8e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_017E5FD26E49D14B , REFERENCE_017E5FD26E49D14B , RUST_A0421B3C28595781 , REFERENCE_A0421B3C28595781 , RUST_17DCB9B797E82F97 , REFERENCE_17DCB9B797E82F97 , RUST_1903E1DFED7EC64B , REFERENCE_1903E1DFED7EC64B , RUST_70658EC18E4C0717 , REFERENCE_70658EC18E4C0717 , RUST_FBB0E012C98ADEC6 , REFERENCE_FBB0E012C98ADEC6 , RUST_BEFA0C46005986C8 , REFERENCE_BEFA0C46005986C8 , RUST_49203C90B8ED8DE4 , REFERENCE_49203C90B8ED8DE4 , RUST_47023F53534C5EA0 , REFERENCE_47023F53534C5EA0 , RUST_1FC793EC55F0DCC9 , REFERENCE_1FC793EC55F0DCC9 , RUST_6C25201D52905E8E , REFERENCE_6C25201D52905E8E] , } , } ,);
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
