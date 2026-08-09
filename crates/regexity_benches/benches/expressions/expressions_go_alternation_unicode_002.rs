//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_002";
regexity::regex!(
    Native0,
    "(?:const|let|var)\\s*\\{([^}]*)\\}\\s*=\\s*(use[A-Z]\\w*)\\s*\\(",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:const|let|var)\\s*\\{([^}]*)\\}\\s*=\\s*(use[A-Z]\\w*)\\s*\\(",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:0\\.0\\.0\\.0|\\[::\\]|127\\.0\\.0\\.1):(\\d+)->",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:0\\.0\\.0\\.0|\\[::\\]|127\\.0\\.0\\.1):(\\d+)->",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([:,])\\s|", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([:,])\\s|", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?i)mutually exclusive|conflicting", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?i)mutually exclusive|conflicting", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)token|key|secret|password|cookie|auth",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?i)token|key|secret|password|cookie|auth",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[A-Za-z]:[/\\\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\\\\w.\\-]*|/(?:home|Users|tmp)/[\\w.\\-/]*",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[A-Za-z]:[/\\\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\\\\w.\\-]*|/(?:home|Users|tmp)/[\\w.\\-/]*",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ".* | .* | .*", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ".* | .* | .*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "class=\"([^\"]*)\"|class='([^']*)'", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "class=\"([^\"]*)\"|class='([^']*)'", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:sk-[a-zA-Z0-9_\\-\\^=]{20,}|api-key-[a-zA-Z0-9_\\-]{16,}|AIza[0-9A-Za-z\\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\\s+[A-Za-z0-9_\\-\\\\.=]{20,})",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:sk-[a-zA-Z0-9_\\-\\^=]{20,}|api-key-[a-zA-Z0-9_\\-]{16,}|AIza[0-9A-Za-z\\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\\s+[A-Za-z0-9_\\-\\\\.=]{20,})",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\x1b\\[[0-9;?]*[ -/]*[@-~]|\\x1b\\][^\\x07\\x1b]*(?:\\x07|\\x1b\\\\)|\\x1b[@-Z\\x5c-_]",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\x1b\\[[0-9;?]*[ -/]*[@-~]|\\x1b\\][^\\x07\\x1b]*(?:\\x07|\\x1b\\\\)|\\x1b[@-Z\\x5c-_]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)/\\*![0-9]* *DEFINER *= *[^*]*\\*/|DEFINER *= *`[^`]*`@`[^`]*`",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)/\\*![0-9]* *DEFINER *= *[^*]*\\*/|DEFINER *= *`[^`]*`@`[^`]*`",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\$\\{[^}]*\\}|\\{\\{[^}]*\\}\\}|\\{[A-Za-z0-9_.-]+\\}|%[sdvq]|__[A-Z0-9_]+__|\\$[A-Z][A-Z0-9_]*",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\$\\{[^}]*\\}|\\{\\{[^}]*\\}\\}|\\{[A-Za-z0-9_.-]+\\}|%[sdvq]|__[A-Z0-9_]+__|\\$[A-Z][A-Z0-9_]*",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\"(?:[^\"\\\\]|\\\\.)*\"|'[^']*'|[^'\"\\s]\\S*[^'\"\\s]?",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\"(?:[^\"\\\\]|\\\\.)*\"|'[^']*'|[^'\"\\s]\\S*[^'\"\\s]?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\+[^/]|[^/]\\+", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\+[^/]|[^/]\\+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 16552usize,
        id: "e090092487a530da",
        pattern: "(?:const|let|var)\\s*\\{([^}]*)\\}\\s*=\\s*(use[A-Z]\\w*)\\s*\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/framework_suppress.go#L108",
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
        index: 15767usize,
        id: "80a9f34e33f9d52b",
        pattern: "(?:0\\.0\\.0\\.0|\\[::\\]|127\\.0\\.0\\.1):(\\d+)->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/onyx-dot-app/onyx/blob/3f11d9ef3492f8beb3d8ae9895e8980f6c589712/cli/internal/deploy/install/status.go#L269",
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
        index: 16610usize,
        id: "cd51ff1a37da413f",
        pattern: "([:,])\\s|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/dbint_test.go#L1224",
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
        index: 16622usize,
        id: "107bcd072cc92f93",
        pattern: "(?i)mutually exclusive|conflicting",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L824",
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
        index: 15814usize,
        id: "6572e78909d740c1",
        pattern: "(?i)token|key|secret|password|cookie|auth",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/productivity/bonusly/internal/learn/journal.go#L67",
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
        index: 16657usize,
        id: "a99aa16406e5a288",
        pattern: "[A-Za-z]:[/\\\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\\\\w.\\-]*|/(?:home|Users|tmp)/[\\w.\\-/]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TokenDanceLab/AgentHub/blob/4b3f236b66cd417b600beb032e0c278891849ce9/edge-server/internal/lifecycle/subagent_result_sanitize.go#L25",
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
        index: 16704usize,
        id: "b667ad2c419dd759",
        pattern: ".* | .* | .*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L197",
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
        index: 16079usize,
        id: "66fce3ca076a7b90",
        pattern: "class=\"([^\"]*)\"|class='([^']*)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zenryokukikai/omoikane/blob/2e16a007977cb5358379f9fd9379fa6f3d8e342c/internal/dashboard/class_css_guard_test.go#L105",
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
        index: 16658usize,
        id: "b948e1fabe592ff6",
        pattern: "(?:sk-[a-zA-Z0-9_\\-\\^=]{20,}|api-key-[a-zA-Z0-9_\\-]{16,}|AIza[0-9A-Za-z\\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}\\.[a-zA-Z0-9_\\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\\s+[A-Za-z0-9_\\-\\\\.=]{20,})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TokenDanceLab/AgentHub/blob/4b3f236b66cd417b600beb032e0c278891849ce9/edge-server/internal/lifecycle/subagent_result_sanitize.go#L37",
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
        index: 15711usize,
        id: "e0d736b6976c25f2",
        pattern: "\\x1b\\[[0-9;?]*[ -/]*[@-~]|\\x1b\\][^\\x07\\x1b]*(?:\\x07|\\x1b\\\\)|\\x1b[@-Z\\x5c-_]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/engine/compressors/terminal.go#L23",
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
        index: 16207usize,
        id: "712c7adf97e4f809",
        pattern: "(?i)/\\*![0-9]* *DEFINER *= *[^*]*\\*/|DEFINER *= *`[^`]*`@`[^`]*`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/tasima/aktar.go#L691",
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
        index: 16485usize,
        id: "364458104159b242",
        pattern: "\\$\\{[^}]*\\}|\\{\\{[^}]*\\}\\}|\\{[A-Za-z0-9_.-]+\\}|%[sdvq]|__[A-Z0-9_]+__|\\$[A-Z][A-Z0-9_]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dee-see/tarpit/blob/75fb2479be86fc90116ce47cb493da27d5090939/internal/extract/extract.go#L55",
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
        index: 265usize,
        id: "b59c2c3963a7f74c",
        pattern: "\"(?:[^\"\\\\]|\\\\.)*\"|'[^']*'|[^'\"\\s]\\S*[^'\"\\s]?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/etcd-io/etcd/blob/23a4e406a2e70a807486b4c40a9e24da493886bf/etcdctl/ctlv3/command/util.go",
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
        index: 6577usize,
        id: "a31165ee59c7c5eb",
        pattern: "\\+[^/]|[^/]\\+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/vault/router.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e090092487a530da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E090092487A530DA,
        GROUP_NAME,
        "count_rust_const_let_var_s_e090092487a530da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e090092487a530da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e090092487a530da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e090092487a530da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e090092487a530da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e090092487a530da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e090092487a530da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e090092487a530da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e090092487a530da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e090092487a530da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e090092487a530da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e090092487a530da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e090092487a530da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e090092487a530da)]
    fn rust_e090092487a530da(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e090092487a530da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e090092487a530da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E090092487A530DA,
        GROUP_NAME,
        "count_rust_const_let_var_s_e090092487a530da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e090092487a530da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e090092487a530da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e090092487a530da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e090092487a530da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e090092487a530da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e090092487a530da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e090092487a530da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e090092487a530da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e090092487a530da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e090092487a530da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e090092487a530da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e090092487a530da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e090092487a530da)]
    fn reference_e090092487a530da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e090092487a530da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80a9f34e33f9d52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80A9F34E33F9D52B,
        GROUP_NAME,
        "count_rust_0_0_0_0_80a9f34e33f9d52b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80a9f34e33f9d52b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80a9f34e33f9d52b)]
    fn rust_80a9f34e33f9d52b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80a9f34e33f9d52b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80a9f34e33f9d52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80A9F34E33F9D52B,
        GROUP_NAME,
        "count_rust_0_0_0_0_80a9f34e33f9d52b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80a9f34e33f9d52b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80a9f34e33f9d52b)]
    fn reference_80a9f34e33f9d52b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80a9f34e33f9d52b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd51ff1a37da413f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CD51FF1A37DA413F, GROUP_NAME, "count_rust_s_cd51ff1a37da413f")]
    #[bench::empty(args = (0usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd51ff1a37da413f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd51ff1a37da413f)]
    fn rust_cd51ff1a37da413f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd51ff1a37da413f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd51ff1a37da413f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD51FF1A37DA413F,
        GROUP_NAME,
        "count_rust_s_cd51ff1a37da413f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd51ff1a37da413f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd51ff1a37da413f)]
    fn reference_cd51ff1a37da413f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd51ff1a37da413f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_107bcd072cc92f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_107BCD072CC92F93,
        GROUP_NAME,
        "count_rust_i_mutually_exclusive_conflic_107bcd072cc92f93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_107bcd072cc92f93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_107bcd072cc92f93)]
    fn rust_107bcd072cc92f93(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_107bcd072cc92f93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_107bcd072cc92f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_107BCD072CC92F93,
        GROUP_NAME,
        "count_rust_i_mutually_exclusive_conflic_107bcd072cc92f93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_107bcd072cc92f93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_107bcd072cc92f93)]
    fn reference_107bcd072cc92f93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_107bcd072cc92f93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6572e78909d740c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6572E78909D740C1,
        GROUP_NAME,
        "count_rust_i_token_key_secret_6572e78909d740c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6572e78909d740c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6572e78909d740c1)]
    fn rust_6572e78909d740c1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6572e78909d740c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6572e78909d740c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6572E78909D740C1,
        GROUP_NAME,
        "count_rust_i_token_key_secret_6572e78909d740c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6572e78909d740c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6572e78909d740c1)]
    fn reference_6572e78909d740c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6572e78909d740c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a99aa16406e5a288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A99AA16406E5A288,
        GROUP_NAME,
        "count_rust_a_za_z_code_a99aa16406e5a288"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a99aa16406e5a288)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a99aa16406e5a288)]
    fn rust_a99aa16406e5a288(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a99aa16406e5a288"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a99aa16406e5a288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A99AA16406E5A288,
        GROUP_NAME,
        "count_rust_a_za_z_code_a99aa16406e5a288"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a99aa16406e5a288)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a99aa16406e5a288)]
    fn reference_a99aa16406e5a288(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a99aa16406e5a288"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b667ad2c419dd759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B667AD2C419DD759,
        GROUP_NAME,
        "count_rust_pattern_b667ad2c419dd759"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b667ad2c419dd759)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b667ad2c419dd759)]
    fn rust_b667ad2c419dd759(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b667ad2c419dd759"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b667ad2c419dd759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B667AD2C419DD759,
        GROUP_NAME,
        "count_rust_pattern_b667ad2c419dd759"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b667ad2c419dd759)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b667ad2c419dd759)]
    fn reference_b667ad2c419dd759(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b667ad2c419dd759"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66fce3ca076a7b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66FCE3CA076A7B90,
        GROUP_NAME,
        "count_rust_class_class_66fce3ca076a7b90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66fce3ca076a7b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66fce3ca076a7b90)]
    fn rust_66fce3ca076a7b90(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66fce3ca076a7b90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66fce3ca076a7b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66FCE3CA076A7B90,
        GROUP_NAME,
        "count_rust_class_class_66fce3ca076a7b90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66fce3ca076a7b90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66fce3ca076a7b90)]
    fn reference_66fce3ca076a7b90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66fce3ca076a7b90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b948e1fabe592ff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B948E1FABE592FF6,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_b948e1fabe592ff6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b948e1fabe592ff6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b948e1fabe592ff6)]
    fn rust_b948e1fabe592ff6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b948e1fabe592ff6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b948e1fabe592ff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B948E1FABE592FF6,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_b948e1fabe592ff6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b948e1fabe592ff6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b948e1fabe592ff6)]
    fn reference_b948e1fabe592ff6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b948e1fabe592ff6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0d736b6976c25f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0D736B6976C25F2,
        GROUP_NAME,
        "count_rust_x1b_0_9_x1b_e0d736b6976c25f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0d736b6976c25f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0d736b6976c25f2)]
    fn rust_e0d736b6976c25f2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0d736b6976c25f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0d736b6976c25f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0D736B6976C25F2,
        GROUP_NAME,
        "count_rust_x1b_0_9_x1b_e0d736b6976c25f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0d736b6976c25f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0d736b6976c25f2)]
    fn reference_e0d736b6976c25f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0d736b6976c25f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_712c7adf97e4f809(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_712C7ADF97E4F809,
        GROUP_NAME,
        "count_rust_i_0_9_definer_712c7adf97e4f809"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::space_run(args = (8usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::alternating(args = (10usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_712c7adf97e4f809)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_712c7adf97e4f809)]
    fn rust_712c7adf97e4f809(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_712c7adf97e4f809"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_712c7adf97e4f809(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_712C7ADF97E4F809,
        GROUP_NAME,
        "count_rust_i_0_9_definer_712c7adf97e4f809"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_712c7adf97e4f809)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_712c7adf97e4f809)]
    fn reference_712c7adf97e4f809(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_712c7adf97e4f809"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_364458104159b242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_364458104159B242,
        GROUP_NAME,
        "count_rust_a_za_z0_9_364458104159b242"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_364458104159b242)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_364458104159b242)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_364458104159b242)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_364458104159b242)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_364458104159b242)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_364458104159b242)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_364458104159b242)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_364458104159b242)]
    #[bench::space_run(args = (8usize), setup = setup_rust_364458104159b242)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_364458104159b242)]
    #[bench::alternating(args = (10usize), setup = setup_rust_364458104159b242)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_364458104159b242)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_364458104159b242)]
    fn rust_364458104159b242(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_364458104159b242"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_364458104159b242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_364458104159B242,
        GROUP_NAME,
        "count_rust_a_za_z0_9_364458104159b242"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_364458104159b242)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_364458104159b242)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_364458104159b242)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_364458104159b242)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_364458104159b242)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_364458104159b242)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_364458104159b242)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_364458104159b242)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_364458104159b242)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_364458104159b242)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_364458104159b242)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_364458104159b242)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_364458104159b242)]
    fn reference_364458104159b242(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_364458104159b242"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b59c2c3963a7f74c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B59C2C3963A7F74C, GROUP_NAME, "count_rust_s_s_s_b59c2c3963a7f74c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b59c2c3963a7f74c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b59c2c3963a7f74c)]
    fn rust_b59c2c3963a7f74c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b59c2c3963a7f74c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b59c2c3963a7f74c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B59C2C3963A7F74C,
        GROUP_NAME,
        "count_rust_s_s_s_b59c2c3963a7f74c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b59c2c3963a7f74c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b59c2c3963a7f74c)]
    fn reference_b59c2c3963a7f74c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b59c2c3963a7f74c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a31165ee59c7c5eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A31165EE59C7C5EB,
        GROUP_NAME,
        "count_rust_pattern_a31165ee59c7c5eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a31165ee59c7c5eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a31165ee59c7c5eb)]
    fn rust_a31165ee59c7c5eb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a31165ee59c7c5eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a31165ee59c7c5eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A31165EE59C7C5EB,
        GROUP_NAME,
        "count_rust_pattern_a31165ee59c7c5eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a31165ee59c7c5eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a31165ee59c7c5eb)]
    fn reference_a31165ee59c7c5eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a31165ee59c7c5eb"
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
                criterion::BenchmarkId::new(RUST_E090092487A530DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e090092487a530da(regime);
                    bencher.iter(|| rust_e090092487a530da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E090092487A530DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e090092487a530da(regime);
                    bencher.iter(|| reference_e090092487a530da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80A9F34E33F9D52B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80a9f34e33f9d52b(regime);
                    bencher.iter(|| rust_80a9f34e33f9d52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80A9F34E33F9D52B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80a9f34e33f9d52b(regime);
                    bencher.iter(|| reference_80a9f34e33f9d52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD51FF1A37DA413F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd51ff1a37da413f(regime);
                    bencher.iter(|| rust_cd51ff1a37da413f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD51FF1A37DA413F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd51ff1a37da413f(regime);
                    bencher.iter(|| reference_cd51ff1a37da413f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_107BCD072CC92F93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_107bcd072cc92f93(regime);
                    bencher.iter(|| rust_107bcd072cc92f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_107BCD072CC92F93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_107bcd072cc92f93(regime);
                    bencher.iter(|| reference_107bcd072cc92f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6572E78909D740C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6572e78909d740c1(regime);
                    bencher.iter(|| rust_6572e78909d740c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6572E78909D740C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6572e78909d740c1(regime);
                    bencher.iter(|| reference_6572e78909d740c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A99AA16406E5A288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a99aa16406e5a288(regime);
                    bencher.iter(|| rust_a99aa16406e5a288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A99AA16406E5A288.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a99aa16406e5a288(regime);
                    bencher.iter(|| reference_a99aa16406e5a288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B667AD2C419DD759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b667ad2c419dd759(regime);
                    bencher.iter(|| rust_b667ad2c419dd759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B667AD2C419DD759.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b667ad2c419dd759(regime);
                    bencher.iter(|| reference_b667ad2c419dd759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66FCE3CA076A7B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66fce3ca076a7b90(regime);
                    bencher.iter(|| rust_66fce3ca076a7b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66FCE3CA076A7B90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66fce3ca076a7b90(regime);
                    bencher.iter(|| reference_66fce3ca076a7b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B948E1FABE592FF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b948e1fabe592ff6(regime);
                    bencher.iter(|| rust_b948e1fabe592ff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B948E1FABE592FF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b948e1fabe592ff6(regime);
                    bencher.iter(|| reference_b948e1fabe592ff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0D736B6976C25F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0d736b6976c25f2(regime);
                    bencher.iter(|| rust_e0d736b6976c25f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0D736B6976C25F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0d736b6976c25f2(regime);
                    bencher.iter(|| reference_e0d736b6976c25f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_712C7ADF97E4F809.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_712c7adf97e4f809(regime);
                    bencher.iter(|| rust_712c7adf97e4f809(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_712C7ADF97E4F809.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_712c7adf97e4f809(regime);
                    bencher.iter(|| reference_712c7adf97e4f809(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_364458104159B242.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_364458104159b242(regime);
                    bencher.iter(|| rust_364458104159b242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_364458104159B242.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_364458104159b242(regime);
                    bencher.iter(|| reference_364458104159b242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B59C2C3963A7F74C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b59c2c3963a7f74c(regime);
                    bencher.iter(|| rust_b59c2c3963a7f74c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B59C2C3963A7F74C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b59c2c3963a7f74c(regime);
                    bencher.iter(|| reference_b59c2c3963a7f74c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A31165EE59C7C5EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a31165ee59c7c5eb(regime);
                    bencher.iter(|| rust_a31165ee59c7c5eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A31165EE59C7C5EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a31165ee59c7c5eb(regime);
                    bencher.iter(|| reference_a31165ee59c7c5eb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E090092487A530DA , REFERENCE_E090092487A530DA , RUST_80A9F34E33F9D52B , REFERENCE_80A9F34E33F9D52B , RUST_CD51FF1A37DA413F , REFERENCE_CD51FF1A37DA413F , RUST_107BCD072CC92F93 , REFERENCE_107BCD072CC92F93 , RUST_6572E78909D740C1 , REFERENCE_6572E78909D740C1 , RUST_A99AA16406E5A288 , REFERENCE_A99AA16406E5A288 , RUST_B667AD2C419DD759 , REFERENCE_B667AD2C419DD759 , RUST_66FCE3CA076A7B90 , REFERENCE_66FCE3CA076A7B90 , RUST_B948E1FABE592FF6 , REFERENCE_B948E1FABE592FF6 , RUST_E0D736B6976C25F2 , REFERENCE_E0D736B6976C25F2 , RUST_712C7ADF97E4F809 , REFERENCE_712C7ADF97E4F809 , RUST_364458104159B242 , REFERENCE_364458104159B242 , RUST_B59C2C3963A7F74C , REFERENCE_B59C2C3963A7F74C , RUST_A31165EE59C7C5EB , REFERENCE_A31165EE59C7C5EB] , } , } ,);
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
