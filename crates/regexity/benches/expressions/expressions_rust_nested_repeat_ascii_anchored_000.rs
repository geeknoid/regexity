//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "(^|/)\\.(git|hg|svn)((8b6c)?\\~[0-9]+)?(/|$)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+$",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^[a-z][a-z0-9-]*(\\.[a-z0-9-]+)+$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-z][a-z0-9]*(_[a-z][a-z0-9]*)*$",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^(\\.\\.?/)+", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^[0-9a-zA-Z_]+(([:\\-.]|(://))[0-9a-zA-Z_]+)*$",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^[0-9a-zA-Z_]+([:\\-][0-9a-zA-Z_]+)*$",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^[a-zA-Z0-9.!#$%&'*+\\/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^[0-9A-F]{2}(:[0-9A-F]{2}){31}$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^\"?(?P<year>[0-9]{4})-(?P<month>[0-9][0-9]?)-(?P<day>[0-9][0-9]?)(?:(?:[Tt]|[ \\t]+)(?P<hour>[0-9][0-9]?):(?P<minute>[0-9]{2}):(?P<second>[0-9]{2})(?P<fraction>\\.[0-9]{0,9})?[ \\t]*(?:(?P<utc>Z)|(?P<offset>(?P<offset_hour>[-+][0-9][0-9]?)(?::(?P<offset_minute>[0-9][0-9]))?))?)?\"?$",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^[$]?[A-Za-z0-9]([-A-Za-z0-9_./]*[A-Za-z0-9])?$",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^#(?:L[0-9]+(?:C[0-9]+)?-L[0-9]+(?:C[0-9]+)?|L[0-9]+)$",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^https?://[a-zA-Z0-9.-]+(/[a-zA-Z0-9./_-]*)?$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)^Wall (?:time|Clock): ([0-9]+(?:\\.[0-9]+)?) seconds$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "\\beyJ[a-zA-Z0-9_-]{5,}\\.[a-zA-Z0-9_-]{5,}(?:\\.[a-zA-Z0-9_-]{5,})?\\b",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "claude-(?:[a-z]+-)?([0-9]+)(?:[.-]([0-9]{1,2}))?(?:[.@-]|$)",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)(?:\\b|_)(?:gnu|glibc|manylinux(?:[0-9_]+)?)(?:\\b|_)",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 2938usize,
        id: "11f8306f1f00713e",
        pattern: "(^|/)\\.(git|hg|svn)((8b6c)?\\~[0-9]+)?(/|$)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/hooks/src/implementations/no_insecure_filenames.rs#L41",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14830usize,
        id: "c040cfd81384ee47",
        pattern: "^[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+$",
        engine: "Rust regex",
        url: "https://github.com/trustoverip/dtgwg-trust-tasks-tf/blob/27401b7d66ffc2855a3119b8de073db14cd38fa2/trust-tasks-rs/src/specs/sync/event/v0_1.rs#L1198",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14412usize,
        id: "f9b43ceda0f809e0",
        pattern: "^[a-z][a-z0-9-]*(\\.[a-z0-9-]+)+$",
        engine: "Rust regex",
        url: "https://github.com/trustoverip/dtgwg-trust-tasks-tf/blob/27401b7d66ffc2855a3119b8de073db14cd38fa2/trust-tasks-rs/src/specs/vtc/members/renew/v0_1.rs#L98",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 11644usize,
        id: "220d2f2ee55914f1",
        pattern: "^[a-z][a-z0-9]*(_[a-z][a-z0-9]*)*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/category.rs#L110",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 9896usize,
        id: "c62bb96e7f4e2311",
        pattern: "^(\\.\\.?/)+",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_util/src/identifier.rs#L240",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14302usize,
        id: "54f86e82ceaac46f",
        pattern: "^[0-9a-zA-Z_]+(([:\\-.]|(://))[0-9a-zA-Z_]+)*$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L94",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14303usize,
        id: "d0f0b01639af2973",
        pattern: "^[0-9a-zA-Z_]+([:\\-][0-9a-zA-Z_]+)*$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L102",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14305usize,
        id: "1b7ddea27dd1df92",
        pattern: "^[a-zA-Z0-9.!#$%&'*+\\/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L114",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14831usize,
        id: "98f93202dd141ff2",
        pattern: "^[0-9A-F]{2}(:[0-9A-F]{2}){31}$",
        engine: "Rust regex",
        url: "https://github.com/trustoverip/dtgwg-trust-tasks-tf/blob/27401b7d66ffc2855a3119b8de073db14cd38fa2/trust-tasks-rs/src/specs/sync/event/v0_1.rs#L1273",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 9142usize,
        id: "4335fa383b6103f0",
        pattern: "^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L358",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8625usize,
        id: "4e84dfdecb8549c7",
        pattern: "^\"?(?P<year>[0-9]{4})-(?P<month>[0-9][0-9]?)-(?P<day>[0-9][0-9]?)(?:(?:[Tt]|[ \\t]+)(?P<hour>[0-9][0-9]?):(?P<minute>[0-9]{2}):(?P<second>[0-9]{2})(?P<fraction>\\.[0-9]{0,9})?[ \\t]*(?:(?P<utc>Z)|(?P<offset>(?P<offset_hour>[-+][0-9][0-9]?)(?::(?P<offset_minute>[0-9][0-9]))?))?)?\"?$",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/content/src/front_matter/datetime.rs#L10",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 10948usize,
        id: "6a437ffa3c4cf285",
        pattern: "^[$]?[A-Za-z0-9]([-A-Za-z0-9_./]*[A-Za-z0-9])?$",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/src/server/config.rs#L627",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14809usize,
        id: "9c544524e6764454",
        pattern: "^#(?:L[0-9]+(?:C[0-9]+)?-L[0-9]+(?:C[0-9]+)?|L[0-9]+)$",
        engine: "Rust regex",
        url: "https://github.com/yceffort/rust-markdownlint/blob/94823412f7376466e46bf6a6ecc4ec275c5895ab/crates/core/src/rules/md051.rs#L29",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 12644usize,
        id: "ad8e27f71d8a41e3",
        pattern: "^https?://[a-zA-Z0-9.-]+(/[a-zA-Z0-9./_-]*)?$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L361",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14448usize,
        id: "f1dcc586e2712074",
        pattern: "(?m)^Wall (?:time|Clock): ([0-9]+(?:\\.[0-9]+)?) seconds$",
        engine: "Rust regex",
        url: "https://github.com/shrey16/kaabil-codex/blob/ac5aaa3f5b5f4acda9211394926fe9d5d546a531/codex-rs/core/tests/suite/shell_serialization.rs#L376",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14611usize,
        id: "d1d13e08fb0e849d",
        pattern: "\\beyJ[a-zA-Z0-9_-]{5,}\\.[a-zA-Z0-9_-]{5,}(?:\\.[a-zA-Z0-9_-]{5,})?\\b",
        engine: "Rust regex",
        url: "https://github.com/blissito/ghostycode/blob/955b860e146f8f78ad4215a4748b19d8354cde61/crates/tui/src/commands/groups/session/export.rs#L783",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14859usize,
        id: "1dbe75e56d03be30",
        pattern: "claude-(?:[a-z]+-)?([0-9]+)(?:[.-]([0-9]{1,2}))?(?:[.@-]|$)",
        engine: "Rust regex",
        url: "https://github.com/zchee/ganja-code/blob/287e1a871195cebf4f30df7a1aeb150cb26aea9d/crates/ganja-provider/src/effort.rs#L561",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 1435usize,
        id: "52aa881632c4efe7",
        pattern: "(?i)(?:\\b|_)(?:gnu|glibc|manylinux(?:[0-9_]+)?)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L184",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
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
    fn setup_native_11f8306f1f00713e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11F8306F1F00713E,
        GROUP_NAME,
        "count_rust_git_hg_svn_8b6c_11f8306f1f00713e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::space_run(args = (8usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::alternating(args = (10usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11f8306f1f00713e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11f8306f1f00713e)]
    fn native_11f8306f1f00713e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11f8306f1f00713e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11f8306f1f00713e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11F8306F1F00713E,
        GROUP_NAME,
        "count_rust_git_hg_svn_8b6c_11f8306f1f00713e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11f8306f1f00713e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11f8306f1f00713e)]
    fn reference_11f8306f1f00713e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11f8306f1f00713e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c040cfd81384ee47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C040CFD81384EE47,
        GROUP_NAME,
        "count_rust_a_za_z_a_c040cfd81384ee47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::space_run(args = (8usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::alternating(args = (10usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c040cfd81384ee47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c040cfd81384ee47)]
    fn native_c040cfd81384ee47(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c040cfd81384ee47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c040cfd81384ee47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C040CFD81384EE47,
        GROUP_NAME,
        "count_rust_a_za_z_a_c040cfd81384ee47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c040cfd81384ee47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c040cfd81384ee47)]
    fn reference_c040cfd81384ee47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c040cfd81384ee47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9b43ceda0f809e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9B43CEDA0F809E0,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f9b43ceda0f809e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9b43ceda0f809e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9b43ceda0f809e0)]
    fn native_f9b43ceda0f809e0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9b43ceda0f809e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9b43ceda0f809e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9B43CEDA0F809E0,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f9b43ceda0f809e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9b43ceda0f809e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9b43ceda0f809e0)]
    fn reference_f9b43ceda0f809e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9b43ceda0f809e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_220d2f2ee55914f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_220D2F2EE55914F1,
        GROUP_NAME,
        "count_rust_a_z_a_z0_220d2f2ee55914f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_220d2f2ee55914f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_220d2f2ee55914f1)]
    fn native_220d2f2ee55914f1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_220d2f2ee55914f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_220d2f2ee55914f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_220D2F2EE55914F1,
        GROUP_NAME,
        "count_rust_a_z_a_z0_220d2f2ee55914f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_220d2f2ee55914f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_220d2f2ee55914f1)]
    fn reference_220d2f2ee55914f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_220d2f2ee55914f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c62bb96e7f4e2311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C62BB96E7F4E2311,
        GROUP_NAME,
        "count_rust_pattern_c62bb96e7f4e2311"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::space_run(args = (8usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::alternating(args = (10usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c62bb96e7f4e2311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c62bb96e7f4e2311)]
    fn native_c62bb96e7f4e2311(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c62bb96e7f4e2311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c62bb96e7f4e2311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C62BB96E7F4E2311,
        GROUP_NAME,
        "count_rust_pattern_c62bb96e7f4e2311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c62bb96e7f4e2311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c62bb96e7f4e2311)]
    fn reference_c62bb96e7f4e2311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c62bb96e7f4e2311"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54f86e82ceaac46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54F86E82CEAAC46F,
        GROUP_NAME,
        "count_rust_0_9a_za_z_54f86e82ceaac46f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::space_run(args = (8usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::alternating(args = (10usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54f86e82ceaac46f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54f86e82ceaac46f)]
    fn native_54f86e82ceaac46f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54f86e82ceaac46f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54f86e82ceaac46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54F86E82CEAAC46F,
        GROUP_NAME,
        "count_rust_0_9a_za_z_54f86e82ceaac46f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54f86e82ceaac46f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54f86e82ceaac46f)]
    fn reference_54f86e82ceaac46f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54f86e82ceaac46f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0f0b01639af2973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0F0B01639AF2973,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d0f0b01639af2973"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0f0b01639af2973)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0f0b01639af2973)]
    fn native_d0f0b01639af2973(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0f0b01639af2973"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0f0b01639af2973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0F0B01639AF2973,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d0f0b01639af2973"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0f0b01639af2973)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0f0b01639af2973)]
    fn reference_d0f0b01639af2973(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0f0b01639af2973"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b7ddea27dd1df92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B7DDEA27DD1DF92,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b7ddea27dd1df92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b7ddea27dd1df92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b7ddea27dd1df92)]
    fn native_1b7ddea27dd1df92(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b7ddea27dd1df92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b7ddea27dd1df92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B7DDEA27DD1DF92,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b7ddea27dd1df92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b7ddea27dd1df92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b7ddea27dd1df92)]
    fn reference_1b7ddea27dd1df92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b7ddea27dd1df92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98f93202dd141ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98F93202DD141FF2,
        GROUP_NAME,
        "count_rust_0_9a_f_2_98f93202dd141ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98f93202dd141ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98f93202dd141ff2)]
    fn native_98f93202dd141ff2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98f93202dd141ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98f93202dd141ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98F93202DD141FF2,
        GROUP_NAME,
        "count_rust_0_9a_f_2_98f93202dd141ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98f93202dd141ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98f93202dd141ff2)]
    fn reference_98f93202dd141ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98f93202dd141ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4335fa383b6103f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4335FA383B6103F0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4335fa383b6103f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4335fa383b6103f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4335fa383b6103f0)]
    fn native_4335fa383b6103f0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4335fa383b6103f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4335fa383b6103f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4335FA383B6103F0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4335fa383b6103f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4335fa383b6103f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4335fa383b6103f0)]
    fn reference_4335fa383b6103f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4335fa383b6103f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e84dfdecb8549c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E84DFDECB8549C7,
        GROUP_NAME,
        "count_rust_p_year_0_9_4e84dfdecb8549c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e84dfdecb8549c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e84dfdecb8549c7)]
    fn native_4e84dfdecb8549c7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e84dfdecb8549c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e84dfdecb8549c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E84DFDECB8549C7,
        GROUP_NAME,
        "count_rust_p_year_0_9_4e84dfdecb8549c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e84dfdecb8549c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e84dfdecb8549c7)]
    fn reference_4e84dfdecb8549c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e84dfdecb8549c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a437ffa3c4cf285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A437FFA3C4CF285,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a437ffa3c4cf285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a437ffa3c4cf285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a437ffa3c4cf285)]
    fn native_6a437ffa3c4cf285(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a437ffa3c4cf285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a437ffa3c4cf285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A437FFA3C4CF285,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a437ffa3c4cf285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a437ffa3c4cf285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a437ffa3c4cf285)]
    fn reference_6a437ffa3c4cf285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a437ffa3c4cf285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c544524e6764454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C544524E6764454,
        GROUP_NAME,
        "count_rust_l_0_9_c_9c544524e6764454"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c544524e6764454)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c544524e6764454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c544524e6764454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c544524e6764454)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c544524e6764454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c544524e6764454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c544524e6764454)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c544524e6764454)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c544524e6764454)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c544524e6764454)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c544524e6764454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c544524e6764454)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c544524e6764454)]
    fn native_9c544524e6764454(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c544524e6764454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c544524e6764454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C544524E6764454,
        GROUP_NAME,
        "count_rust_l_0_9_c_9c544524e6764454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c544524e6764454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c544524e6764454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c544524e6764454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c544524e6764454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c544524e6764454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c544524e6764454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c544524e6764454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c544524e6764454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c544524e6764454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c544524e6764454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c544524e6764454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c544524e6764454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c544524e6764454)]
    fn reference_9c544524e6764454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c544524e6764454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad8e27f71d8a41e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD8E27F71D8A41E3,
        GROUP_NAME,
        "count_rust_https_a_za_z0_ad8e27f71d8a41e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad8e27f71d8a41e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad8e27f71d8a41e3)]
    fn native_ad8e27f71d8a41e3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad8e27f71d8a41e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad8e27f71d8a41e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD8E27F71D8A41E3,
        GROUP_NAME,
        "count_rust_https_a_za_z0_ad8e27f71d8a41e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad8e27f71d8a41e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad8e27f71d8a41e3)]
    fn reference_ad8e27f71d8a41e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad8e27f71d8a41e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1dcc586e2712074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1DCC586E2712074,
        GROUP_NAME,
        "count_rust_m_wall_time_clock_f1dcc586e2712074"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1dcc586e2712074)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1dcc586e2712074)]
    fn native_f1dcc586e2712074(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1dcc586e2712074"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1dcc586e2712074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1DCC586E2712074,
        GROUP_NAME,
        "count_rust_m_wall_time_clock_f1dcc586e2712074"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1dcc586e2712074)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1dcc586e2712074)]
    fn reference_f1dcc586e2712074(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1dcc586e2712074"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1d13e08fb0e849d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1D13E08FB0E849D,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_d1d13e08fb0e849d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1d13e08fb0e849d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1d13e08fb0e849d)]
    fn native_d1d13e08fb0e849d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1d13e08fb0e849d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1d13e08fb0e849d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1D13E08FB0E849D,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_d1d13e08fb0e849d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1d13e08fb0e849d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1d13e08fb0e849d)]
    fn reference_d1d13e08fb0e849d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1d13e08fb0e849d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1dbe75e56d03be30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DBE75E56D03BE30,
        GROUP_NAME,
        "count_rust_claude_a_z_0_1dbe75e56d03be30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::space_run(args = (8usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::alternating(args = (10usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1dbe75e56d03be30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1dbe75e56d03be30)]
    fn native_1dbe75e56d03be30(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1dbe75e56d03be30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dbe75e56d03be30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DBE75E56D03BE30,
        GROUP_NAME,
        "count_rust_claude_a_z_0_1dbe75e56d03be30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dbe75e56d03be30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dbe75e56d03be30)]
    fn reference_1dbe75e56d03be30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dbe75e56d03be30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52aa881632c4efe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52AA881632C4EFE7,
        GROUP_NAME,
        "count_rust_i_b_gnu_glibc_52aa881632c4efe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::space_run(args = (8usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::alternating(args = (10usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52aa881632c4efe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52aa881632c4efe7)]
    fn native_52aa881632c4efe7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52aa881632c4efe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52aa881632c4efe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52AA881632C4EFE7,
        GROUP_NAME,
        "count_rust_i_b_gnu_glibc_52aa881632c4efe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52aa881632c4efe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52aa881632c4efe7)]
    fn reference_52aa881632c4efe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52aa881632c4efe7"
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
                criterion::BenchmarkId::new(NATIVE_11F8306F1F00713E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11f8306f1f00713e(regime);
                    bencher.iter(|| native_11f8306f1f00713e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11F8306F1F00713E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11f8306f1f00713e(regime);
                    bencher.iter(|| reference_11f8306f1f00713e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C040CFD81384EE47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c040cfd81384ee47(regime);
                    bencher.iter(|| native_c040cfd81384ee47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C040CFD81384EE47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c040cfd81384ee47(regime);
                    bencher.iter(|| reference_c040cfd81384ee47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9B43CEDA0F809E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9b43ceda0f809e0(regime);
                    bencher.iter(|| native_f9b43ceda0f809e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9B43CEDA0F809E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9b43ceda0f809e0(regime);
                    bencher.iter(|| reference_f9b43ceda0f809e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_220D2F2EE55914F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_220d2f2ee55914f1(regime);
                    bencher.iter(|| native_220d2f2ee55914f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_220D2F2EE55914F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_220d2f2ee55914f1(regime);
                    bencher.iter(|| reference_220d2f2ee55914f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C62BB96E7F4E2311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c62bb96e7f4e2311(regime);
                    bencher.iter(|| native_c62bb96e7f4e2311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C62BB96E7F4E2311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c62bb96e7f4e2311(regime);
                    bencher.iter(|| reference_c62bb96e7f4e2311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54F86E82CEAAC46F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54f86e82ceaac46f(regime);
                    bencher.iter(|| native_54f86e82ceaac46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54F86E82CEAAC46F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54f86e82ceaac46f(regime);
                    bencher.iter(|| reference_54f86e82ceaac46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0F0B01639AF2973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0f0b01639af2973(regime);
                    bencher.iter(|| native_d0f0b01639af2973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0F0B01639AF2973.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0f0b01639af2973(regime);
                    bencher.iter(|| reference_d0f0b01639af2973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B7DDEA27DD1DF92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b7ddea27dd1df92(regime);
                    bencher.iter(|| native_1b7ddea27dd1df92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B7DDEA27DD1DF92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b7ddea27dd1df92(regime);
                    bencher.iter(|| reference_1b7ddea27dd1df92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98F93202DD141FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98f93202dd141ff2(regime);
                    bencher.iter(|| native_98f93202dd141ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98F93202DD141FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98f93202dd141ff2(regime);
                    bencher.iter(|| reference_98f93202dd141ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4335FA383B6103F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4335fa383b6103f0(regime);
                    bencher.iter(|| native_4335fa383b6103f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4335FA383B6103F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4335fa383b6103f0(regime);
                    bencher.iter(|| reference_4335fa383b6103f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E84DFDECB8549C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e84dfdecb8549c7(regime);
                    bencher.iter(|| native_4e84dfdecb8549c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E84DFDECB8549C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e84dfdecb8549c7(regime);
                    bencher.iter(|| reference_4e84dfdecb8549c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A437FFA3C4CF285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a437ffa3c4cf285(regime);
                    bencher.iter(|| native_6a437ffa3c4cf285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A437FFA3C4CF285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a437ffa3c4cf285(regime);
                    bencher.iter(|| reference_6a437ffa3c4cf285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C544524E6764454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c544524e6764454(regime);
                    bencher.iter(|| native_9c544524e6764454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C544524E6764454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c544524e6764454(regime);
                    bencher.iter(|| reference_9c544524e6764454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD8E27F71D8A41E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad8e27f71d8a41e3(regime);
                    bencher.iter(|| native_ad8e27f71d8a41e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD8E27F71D8A41E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad8e27f71d8a41e3(regime);
                    bencher.iter(|| reference_ad8e27f71d8a41e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1DCC586E2712074.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1dcc586e2712074(regime);
                    bencher.iter(|| native_f1dcc586e2712074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1DCC586E2712074.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1dcc586e2712074(regime);
                    bencher.iter(|| reference_f1dcc586e2712074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1D13E08FB0E849D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1d13e08fb0e849d(regime);
                    bencher.iter(|| native_d1d13e08fb0e849d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1D13E08FB0E849D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1d13e08fb0e849d(regime);
                    bencher.iter(|| reference_d1d13e08fb0e849d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DBE75E56D03BE30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1dbe75e56d03be30(regime);
                    bencher.iter(|| native_1dbe75e56d03be30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DBE75E56D03BE30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dbe75e56d03be30(regime);
                    bencher.iter(|| reference_1dbe75e56d03be30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52AA881632C4EFE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52aa881632c4efe7(regime);
                    bencher.iter(|| native_52aa881632c4efe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52AA881632C4EFE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52aa881632c4efe7(regime);
                    bencher.iter(|| reference_52aa881632c4efe7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_11F8306F1F00713E , REFERENCE_11F8306F1F00713E , NATIVE_C040CFD81384EE47 , REFERENCE_C040CFD81384EE47 , NATIVE_F9B43CEDA0F809E0 , REFERENCE_F9B43CEDA0F809E0 , NATIVE_220D2F2EE55914F1 , REFERENCE_220D2F2EE55914F1 , NATIVE_C62BB96E7F4E2311 , REFERENCE_C62BB96E7F4E2311 , NATIVE_54F86E82CEAAC46F , REFERENCE_54F86E82CEAAC46F , NATIVE_D0F0B01639AF2973 , REFERENCE_D0F0B01639AF2973 , NATIVE_1B7DDEA27DD1DF92 , REFERENCE_1B7DDEA27DD1DF92 , NATIVE_98F93202DD141FF2 , REFERENCE_98F93202DD141FF2 , NATIVE_4335FA383B6103F0 , REFERENCE_4335FA383B6103F0 , NATIVE_4E84DFDECB8549C7 , REFERENCE_4E84DFDECB8549C7 , NATIVE_6A437FFA3C4CF285 , REFERENCE_6A437FFA3C4CF285 , NATIVE_9C544524E6764454 , REFERENCE_9C544524E6764454 , NATIVE_AD8E27F71D8A41E3 , REFERENCE_AD8E27F71D8A41E3 , NATIVE_F1DCC586E2712074 , REFERENCE_F1DCC586E2712074 , NATIVE_D1D13E08FB0E849D , REFERENCE_D1D13E08FB0E849D , NATIVE_1DBE75E56D03BE30 , REFERENCE_1DBE75E56D03BE30 , NATIVE_52AA881632C4EFE7 , REFERENCE_52AA881632C4EFE7] , } , } ,);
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
