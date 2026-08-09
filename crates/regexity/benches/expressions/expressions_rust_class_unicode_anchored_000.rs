//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_class_unicode_anchored_000";
regexity::regex!(Native0, "(?i)^(LOCK BINLOG FOR BACKUP)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)^(LOCK TABLES FOR BACKUP)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?i)^(SELECT \\$\\$)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)^(SELECT TIMEDIFF\\(NOW\\(\\), UTC_TIMESTAMP\\(\\)\\))",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)^(SHOW ALL SLAVES STATUS)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)^(SHOW MASTER STATUS)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^(..)/(..) => (...)/(...)/(...)$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(...)/(...)/(...) => (....)/(....)/(....)/(....)$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^[^\\s]", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\A(?i:ß)\\z", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?i)^SUCCESS", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?i)^SHASUMS", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^\\[if\\s[^\\]+]", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?i)\\bmerged as\\b", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(?i)\\bresume", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\b20\\d\\d-\\d\\d-\\d\\d\\b", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "[^;]$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 1530usize,
        id: "00bdda037feb6b7e",
        pattern: "(?i)^(LOCK BINLOG FOR BACKUP)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L85",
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
        index: 1531usize,
        id: "eac5ddbbd17098de",
        pattern: "(?i)^(LOCK TABLES FOR BACKUP)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L86",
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
        index: 1537usize,
        id: "737a7306feca311b",
        pattern: "(?i)^(SELECT \\$\\$)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L73",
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
        index: 1536usize,
        id: "739dd8697dc9c7fd",
        pattern: "(?i)^(SELECT TIMEDIFF\\(NOW\\(\\), UTC_TIMESTAMP\\(\\)\\))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L46",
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
        index: 1550usize,
        id: "93c67fc34200db57",
        pattern: "(?i)^(SHOW ALL SLAVES STATUS)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L84",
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
        index: 1551usize,
        id: "4268056120b17964",
        pattern: "(?i)^(SHOW MASTER STATUS)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L83",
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
        index: 14356usize,
        id: "549ba2035574e1a6",
        pattern: "^(..)/(..) => (...)/(...)/(...)$",
        engine: "Rust regex",
        url: "https://github.com/alokmenghrajani/adventofcode/blob/6cc03075f8ac89e10aef2ed1bf1cf19e4ac4365d/src/year_2017/day21.rs#L18",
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
        index: 14357usize,
        id: "5485e0e19c04832e",
        pattern: "^(...)/(...)/(...) => (....)/(....)/(....)/(....)$",
        engine: "Rust regex",
        url: "https://github.com/alokmenghrajani/adventofcode/blob/6cc03075f8ac89e10aef2ed1bf1cf19e4ac4365d/src/year_2017/day21.rs#L19",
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
        index: 14260usize,
        id: "a4e7ced7ef60c818",
        pattern: "^[^\\s]",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L431",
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
        index: 14687usize,
        id: "6889d17abac09527",
        pattern: "\\A(?i:ß)\\z",
        engine: "Rust regex",
        url: "https://github.com/Dicklesworthstone/asupersync/blob/03ac9e62efa41027ddb4cd6561e37ce3d86eacb7/tests/regex_folding_boundary_contract.rs#L392",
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
        index: 14727usize,
        id: "2f2161a867f98663",
        pattern: "(?i)^SUCCESS",
        engine: "Rust regex",
        url: "https://github.com/webosbrew/ares-cli-rs/blob/bb5ce08e8d7ae2dd9a136f521f0a73cd81e4acee/ares-install/src/install.rs#L262",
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
        index: 1569usize,
        id: "eec51c47724931ae",
        pattern: "(?i)^SHASUMS",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L889",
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
        index: 11928usize,
        id: "ac1a30eb25a4c8d0",
        pattern: "^\\[if\\s[^\\]+]",
        engine: "Rust regex",
        url: "https://github.com/swc-project/swc/blob/b4d11a99fd79c54486a9466c1477a9eb0e07b443/bindings/binding_html_node/src/lib.rs#L193",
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
        index: 14705usize,
        id: "d1e36703db60ea0e",
        pattern: "(?i)\\bmerged as\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L352",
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
        index: 14710usize,
        id: "af428ac7e739832f",
        pattern: "(?i)\\bresume",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L357",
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
        index: 14712usize,
        id: "f1d8c0ee2516ba35",
        pattern: "\\b20\\d\\d-\\d\\d-\\d\\d\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L359",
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
        index: 14262usize,
        id: "001b61fdacb21954",
        pattern: "[^;]$",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L548",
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
];
mod measurements {
    use super::*;
    fn setup_native_00bdda037feb6b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00BDDA037FEB6B7E,
        GROUP_NAME,
        "count_rust_i_lock_binlog_for_00bdda037feb6b7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00bdda037feb6b7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00bdda037feb6b7e)]
    fn native_00bdda037feb6b7e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00bdda037feb6b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00bdda037feb6b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00BDDA037FEB6B7E,
        GROUP_NAME,
        "count_rust_i_lock_binlog_for_00bdda037feb6b7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00bdda037feb6b7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00bdda037feb6b7e)]
    fn reference_00bdda037feb6b7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00bdda037feb6b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eac5ddbbd17098de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAC5DDBBD17098DE,
        GROUP_NAME,
        "count_rust_i_lock_tables_for_eac5ddbbd17098de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::space_run(args = (8usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::alternating(args = (10usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eac5ddbbd17098de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eac5ddbbd17098de)]
    fn native_eac5ddbbd17098de(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eac5ddbbd17098de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eac5ddbbd17098de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAC5DDBBD17098DE,
        GROUP_NAME,
        "count_rust_i_lock_tables_for_eac5ddbbd17098de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eac5ddbbd17098de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eac5ddbbd17098de)]
    fn reference_eac5ddbbd17098de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eac5ddbbd17098de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_737a7306feca311b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_737A7306FECA311B,
        GROUP_NAME,
        "count_rust_i_select_737a7306feca311b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_737a7306feca311b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_737a7306feca311b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_737a7306feca311b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_737a7306feca311b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_737a7306feca311b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_737a7306feca311b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_737a7306feca311b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_737a7306feca311b)]
    #[bench::space_run(args = (8usize), setup = setup_native_737a7306feca311b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_737a7306feca311b)]
    #[bench::alternating(args = (10usize), setup = setup_native_737a7306feca311b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_737a7306feca311b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_737a7306feca311b)]
    fn native_737a7306feca311b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_737a7306feca311b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_737a7306feca311b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_737A7306FECA311B,
        GROUP_NAME,
        "count_rust_i_select_737a7306feca311b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_737a7306feca311b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_737a7306feca311b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_737a7306feca311b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_737a7306feca311b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_737a7306feca311b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_737a7306feca311b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_737a7306feca311b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_737a7306feca311b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_737a7306feca311b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_737a7306feca311b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_737a7306feca311b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_737a7306feca311b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_737a7306feca311b)]
    fn reference_737a7306feca311b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_737a7306feca311b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_739dd8697dc9c7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_739DD8697DC9C7FD,
        GROUP_NAME,
        "count_rust_i_select_timediff_now_739dd8697dc9c7fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_739dd8697dc9c7fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_739dd8697dc9c7fd)]
    fn native_739dd8697dc9c7fd(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_739dd8697dc9c7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_739dd8697dc9c7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_739DD8697DC9C7FD,
        GROUP_NAME,
        "count_rust_i_select_timediff_now_739dd8697dc9c7fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_739dd8697dc9c7fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_739dd8697dc9c7fd)]
    fn reference_739dd8697dc9c7fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_739dd8697dc9c7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93c67fc34200db57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93C67FC34200DB57,
        GROUP_NAME,
        "count_rust_i_show_all_slaves_93c67fc34200db57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93c67fc34200db57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93c67fc34200db57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93c67fc34200db57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93c67fc34200db57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93c67fc34200db57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93c67fc34200db57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93c67fc34200db57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93c67fc34200db57)]
    #[bench::space_run(args = (8usize), setup = setup_native_93c67fc34200db57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93c67fc34200db57)]
    #[bench::alternating(args = (10usize), setup = setup_native_93c67fc34200db57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93c67fc34200db57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93c67fc34200db57)]
    fn native_93c67fc34200db57(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93c67fc34200db57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93c67fc34200db57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93C67FC34200DB57,
        GROUP_NAME,
        "count_rust_i_show_all_slaves_93c67fc34200db57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93c67fc34200db57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93c67fc34200db57)]
    fn reference_93c67fc34200db57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93c67fc34200db57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4268056120b17964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4268056120B17964,
        GROUP_NAME,
        "count_rust_i_show_master_status_4268056120b17964"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4268056120b17964)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4268056120b17964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4268056120b17964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4268056120b17964)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4268056120b17964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4268056120b17964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4268056120b17964)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4268056120b17964)]
    #[bench::space_run(args = (8usize), setup = setup_native_4268056120b17964)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4268056120b17964)]
    #[bench::alternating(args = (10usize), setup = setup_native_4268056120b17964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4268056120b17964)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4268056120b17964)]
    fn native_4268056120b17964(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4268056120b17964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4268056120b17964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4268056120B17964,
        GROUP_NAME,
        "count_rust_i_show_master_status_4268056120b17964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4268056120b17964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4268056120b17964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4268056120b17964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4268056120b17964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4268056120b17964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4268056120b17964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4268056120b17964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4268056120b17964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4268056120b17964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4268056120b17964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4268056120b17964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4268056120b17964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4268056120b17964)]
    fn reference_4268056120b17964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4268056120b17964"
        );
        std::hint::black_box(result)
    }
    fn setup_native_549ba2035574e1a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_549BA2035574E1A6,
        GROUP_NAME,
        "count_rust_pattern_549ba2035574e1a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_549ba2035574e1a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_549ba2035574e1a6)]
    fn native_549ba2035574e1a6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_549ba2035574e1a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_549ba2035574e1a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_549BA2035574E1A6,
        GROUP_NAME,
        "count_rust_pattern_549ba2035574e1a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_549ba2035574e1a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_549ba2035574e1a6)]
    fn reference_549ba2035574e1a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_549ba2035574e1a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5485e0e19c04832e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5485E0E19C04832E,
        GROUP_NAME,
        "count_rust_pattern_5485e0e19c04832e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5485e0e19c04832e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5485e0e19c04832e)]
    fn native_5485e0e19c04832e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5485e0e19c04832e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5485e0e19c04832e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5485E0E19C04832E,
        GROUP_NAME,
        "count_rust_pattern_5485e0e19c04832e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5485e0e19c04832e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5485e0e19c04832e)]
    fn reference_5485e0e19c04832e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5485e0e19c04832e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4e7ced7ef60c818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A4E7CED7EF60C818, GROUP_NAME, "count_rust_s_a4e7ced7ef60c818")]
    #[bench::empty(args = (0usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4e7ced7ef60c818)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4e7ced7ef60c818)]
    fn native_a4e7ced7ef60c818(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4e7ced7ef60c818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4e7ced7ef60c818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4E7CED7EF60C818,
        GROUP_NAME,
        "count_rust_s_a4e7ced7ef60c818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4e7ced7ef60c818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4e7ced7ef60c818)]
    fn reference_a4e7ced7ef60c818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4e7ced7ef60c818"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6889d17abac09527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6889D17ABAC09527,
        GROUP_NAME,
        "count_rust_a_i_z_6889d17abac09527"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6889d17abac09527)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6889d17abac09527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6889d17abac09527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6889d17abac09527)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6889d17abac09527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6889d17abac09527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6889d17abac09527)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6889d17abac09527)]
    #[bench::space_run(args = (8usize), setup = setup_native_6889d17abac09527)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6889d17abac09527)]
    #[bench::alternating(args = (10usize), setup = setup_native_6889d17abac09527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6889d17abac09527)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6889d17abac09527)]
    fn native_6889d17abac09527(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6889d17abac09527"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6889d17abac09527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6889D17ABAC09527,
        GROUP_NAME,
        "count_rust_a_i_z_6889d17abac09527"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6889d17abac09527)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6889d17abac09527)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6889d17abac09527)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6889d17abac09527)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6889d17abac09527)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6889d17abac09527)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6889d17abac09527)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6889d17abac09527)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6889d17abac09527)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6889d17abac09527)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6889d17abac09527)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6889d17abac09527)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6889d17abac09527)]
    fn reference_6889d17abac09527(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6889d17abac09527"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f2161a867f98663(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F2161A867F98663,
        GROUP_NAME,
        "count_rust_i_success_2f2161a867f98663"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f2161a867f98663)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f2161a867f98663)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f2161a867f98663)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f2161a867f98663)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f2161a867f98663)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f2161a867f98663)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f2161a867f98663)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f2161a867f98663)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f2161a867f98663)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f2161a867f98663)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f2161a867f98663)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f2161a867f98663)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f2161a867f98663)]
    fn native_2f2161a867f98663(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f2161a867f98663"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f2161a867f98663(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F2161A867F98663,
        GROUP_NAME,
        "count_rust_i_success_2f2161a867f98663"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f2161a867f98663)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f2161a867f98663)]
    fn reference_2f2161a867f98663(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f2161a867f98663"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eec51c47724931ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEC51C47724931AE,
        GROUP_NAME,
        "count_rust_i_shasums_eec51c47724931ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eec51c47724931ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eec51c47724931ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eec51c47724931ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eec51c47724931ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eec51c47724931ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eec51c47724931ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eec51c47724931ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eec51c47724931ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_eec51c47724931ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eec51c47724931ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_eec51c47724931ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eec51c47724931ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eec51c47724931ae)]
    fn native_eec51c47724931ae(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eec51c47724931ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eec51c47724931ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEC51C47724931AE,
        GROUP_NAME,
        "count_rust_i_shasums_eec51c47724931ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eec51c47724931ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eec51c47724931ae)]
    fn reference_eec51c47724931ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eec51c47724931ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac1a30eb25a4c8d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC1A30EB25A4C8D0,
        GROUP_NAME,
        "count_rust_if_s_ac1a30eb25a4c8d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac1a30eb25a4c8d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac1a30eb25a4c8d0)]
    fn native_ac1a30eb25a4c8d0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac1a30eb25a4c8d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac1a30eb25a4c8d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC1A30EB25A4C8D0,
        GROUP_NAME,
        "count_rust_if_s_ac1a30eb25a4c8d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac1a30eb25a4c8d0)]
    fn reference_ac1a30eb25a4c8d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac1a30eb25a4c8d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1e36703db60ea0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1E36703DB60EA0E,
        GROUP_NAME,
        "count_rust_i_bmerged_as_b_d1e36703db60ea0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1e36703db60ea0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1e36703db60ea0e)]
    fn native_d1e36703db60ea0e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1e36703db60ea0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1e36703db60ea0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1E36703DB60EA0E,
        GROUP_NAME,
        "count_rust_i_bmerged_as_b_d1e36703db60ea0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1e36703db60ea0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1e36703db60ea0e)]
    fn reference_d1e36703db60ea0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1e36703db60ea0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af428ac7e739832f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF428AC7E739832F,
        GROUP_NAME,
        "count_rust_i_bresume_af428ac7e739832f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af428ac7e739832f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af428ac7e739832f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af428ac7e739832f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af428ac7e739832f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af428ac7e739832f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af428ac7e739832f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af428ac7e739832f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af428ac7e739832f)]
    #[bench::space_run(args = (8usize), setup = setup_native_af428ac7e739832f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af428ac7e739832f)]
    #[bench::alternating(args = (10usize), setup = setup_native_af428ac7e739832f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af428ac7e739832f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af428ac7e739832f)]
    fn native_af428ac7e739832f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af428ac7e739832f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af428ac7e739832f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF428AC7E739832F,
        GROUP_NAME,
        "count_rust_i_bresume_af428ac7e739832f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af428ac7e739832f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af428ac7e739832f)]
    fn reference_af428ac7e739832f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af428ac7e739832f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1d8c0ee2516ba35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1D8C0EE2516BA35,
        GROUP_NAME,
        "count_rust_b20_d_d_d_f1d8c0ee2516ba35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1d8c0ee2516ba35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1d8c0ee2516ba35)]
    fn native_f1d8c0ee2516ba35(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1d8c0ee2516ba35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1d8c0ee2516ba35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1D8C0EE2516BA35,
        GROUP_NAME,
        "count_rust_b20_d_d_d_f1d8c0ee2516ba35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1d8c0ee2516ba35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1d8c0ee2516ba35)]
    fn reference_f1d8c0ee2516ba35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1d8c0ee2516ba35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_001b61fdacb21954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_001B61FDACB21954,
        GROUP_NAME,
        "count_rust_pattern_001b61fdacb21954"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_001b61fdacb21954)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_001b61fdacb21954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_001b61fdacb21954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_001b61fdacb21954)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_001b61fdacb21954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_001b61fdacb21954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_001b61fdacb21954)]
    #[bench::zero_run(args = (7usize), setup = setup_native_001b61fdacb21954)]
    #[bench::space_run(args = (8usize), setup = setup_native_001b61fdacb21954)]
    #[bench::newline_run(args = (9usize), setup = setup_native_001b61fdacb21954)]
    #[bench::alternating(args = (10usize), setup = setup_native_001b61fdacb21954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_001b61fdacb21954)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_001b61fdacb21954)]
    fn native_001b61fdacb21954(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_001b61fdacb21954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_001b61fdacb21954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_001B61FDACB21954,
        GROUP_NAME,
        "count_rust_pattern_001b61fdacb21954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_001b61fdacb21954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_001b61fdacb21954)]
    fn reference_001b61fdacb21954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_001b61fdacb21954"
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
                criterion::BenchmarkId::new(NATIVE_00BDDA037FEB6B7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00bdda037feb6b7e(regime);
                    bencher.iter(|| native_00bdda037feb6b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00BDDA037FEB6B7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00bdda037feb6b7e(regime);
                    bencher.iter(|| reference_00bdda037feb6b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAC5DDBBD17098DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eac5ddbbd17098de(regime);
                    bencher.iter(|| native_eac5ddbbd17098de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAC5DDBBD17098DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eac5ddbbd17098de(regime);
                    bencher.iter(|| reference_eac5ddbbd17098de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_737A7306FECA311B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_737a7306feca311b(regime);
                    bencher.iter(|| native_737a7306feca311b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_737A7306FECA311B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_737a7306feca311b(regime);
                    bencher.iter(|| reference_737a7306feca311b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_739DD8697DC9C7FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_739dd8697dc9c7fd(regime);
                    bencher.iter(|| native_739dd8697dc9c7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_739DD8697DC9C7FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_739dd8697dc9c7fd(regime);
                    bencher.iter(|| reference_739dd8697dc9c7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93C67FC34200DB57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93c67fc34200db57(regime);
                    bencher.iter(|| native_93c67fc34200db57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93C67FC34200DB57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93c67fc34200db57(regime);
                    bencher.iter(|| reference_93c67fc34200db57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4268056120B17964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4268056120b17964(regime);
                    bencher.iter(|| native_4268056120b17964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4268056120B17964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4268056120b17964(regime);
                    bencher.iter(|| reference_4268056120b17964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_549BA2035574E1A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_549ba2035574e1a6(regime);
                    bencher.iter(|| native_549ba2035574e1a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_549BA2035574E1A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_549ba2035574e1a6(regime);
                    bencher.iter(|| reference_549ba2035574e1a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5485E0E19C04832E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5485e0e19c04832e(regime);
                    bencher.iter(|| native_5485e0e19c04832e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5485E0E19C04832E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5485e0e19c04832e(regime);
                    bencher.iter(|| reference_5485e0e19c04832e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4E7CED7EF60C818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4e7ced7ef60c818(regime);
                    bencher.iter(|| native_a4e7ced7ef60c818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4E7CED7EF60C818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4e7ced7ef60c818(regime);
                    bencher.iter(|| reference_a4e7ced7ef60c818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6889D17ABAC09527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6889d17abac09527(regime);
                    bencher.iter(|| native_6889d17abac09527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6889D17ABAC09527.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6889d17abac09527(regime);
                    bencher.iter(|| reference_6889d17abac09527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F2161A867F98663.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f2161a867f98663(regime);
                    bencher.iter(|| native_2f2161a867f98663(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F2161A867F98663.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f2161a867f98663(regime);
                    bencher.iter(|| reference_2f2161a867f98663(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEC51C47724931AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eec51c47724931ae(regime);
                    bencher.iter(|| native_eec51c47724931ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEC51C47724931AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eec51c47724931ae(regime);
                    bencher.iter(|| reference_eec51c47724931ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC1A30EB25A4C8D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac1a30eb25a4c8d0(regime);
                    bencher.iter(|| native_ac1a30eb25a4c8d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC1A30EB25A4C8D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac1a30eb25a4c8d0(regime);
                    bencher.iter(|| reference_ac1a30eb25a4c8d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1E36703DB60EA0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1e36703db60ea0e(regime);
                    bencher.iter(|| native_d1e36703db60ea0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1E36703DB60EA0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1e36703db60ea0e(regime);
                    bencher.iter(|| reference_d1e36703db60ea0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF428AC7E739832F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af428ac7e739832f(regime);
                    bencher.iter(|| native_af428ac7e739832f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF428AC7E739832F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af428ac7e739832f(regime);
                    bencher.iter(|| reference_af428ac7e739832f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1D8C0EE2516BA35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1d8c0ee2516ba35(regime);
                    bencher.iter(|| native_f1d8c0ee2516ba35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1D8C0EE2516BA35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1d8c0ee2516ba35(regime);
                    bencher.iter(|| reference_f1d8c0ee2516ba35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_001B61FDACB21954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_001b61fdacb21954(regime);
                    bencher.iter(|| native_001b61fdacb21954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_001B61FDACB21954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_001b61fdacb21954(regime);
                    bencher.iter(|| reference_001b61fdacb21954(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_00BDDA037FEB6B7E , REFERENCE_00BDDA037FEB6B7E , NATIVE_EAC5DDBBD17098DE , REFERENCE_EAC5DDBBD17098DE , NATIVE_737A7306FECA311B , REFERENCE_737A7306FECA311B , NATIVE_739DD8697DC9C7FD , REFERENCE_739DD8697DC9C7FD , NATIVE_93C67FC34200DB57 , REFERENCE_93C67FC34200DB57 , NATIVE_4268056120B17964 , REFERENCE_4268056120B17964 , NATIVE_549BA2035574E1A6 , REFERENCE_549BA2035574E1A6 , NATIVE_5485E0E19C04832E , REFERENCE_5485E0E19C04832E , NATIVE_A4E7CED7EF60C818 , REFERENCE_A4E7CED7EF60C818 , NATIVE_6889D17ABAC09527 , REFERENCE_6889D17ABAC09527 , NATIVE_2F2161A867F98663 , REFERENCE_2F2161A867F98663 , NATIVE_EEC51C47724931AE , REFERENCE_EEC51C47724931AE , NATIVE_AC1A30EB25A4C8D0 , REFERENCE_AC1A30EB25A4C8D0 , NATIVE_D1E36703DB60EA0E , REFERENCE_D1E36703DB60EA0E , NATIVE_AF428AC7E739832F , REFERENCE_AF428AC7E739832F , NATIVE_F1D8C0EE2516BA35 , REFERENCE_F1D8C0EE2516BA35 , NATIVE_001B61FDACB21954 , REFERENCE_001B61FDACB21954] , } , } ,);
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
