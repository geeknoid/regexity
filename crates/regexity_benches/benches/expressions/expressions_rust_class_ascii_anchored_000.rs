//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_class_ascii_anchored_000";
regexity::regex!(Native0, "(\\.|\\?|;|!|,|\\-)$", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^([A-Za-z]:[/\\\\])", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^id = '(C|X|B)' OR id = '(C|X|B)' OR id = '(C|X|B)'$",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^use[A-Z0-9]", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^next[/\\\\]dist[/\\\\]compiled[/\\\\]next-server",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^next[/\\\\]dist[/\\\\]shared[/\\\\]lib[/\\\\]image-loader",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)\\bin\\b", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?i)\\bpanic\\b", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?i)\\berror\\b", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)\\bfailed\\b", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?i)\\blanded\\b", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?i)\\bfailure\\b", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?i)\\bpending\\b", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?i)\\bawaiting\\b", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(?i)\\bexception\\b", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
static ENTRIES: [support::Entry; 15usize] = [
    support::Entry {
        local: 0usize,
        index: 14009usize,
        id: "fa57b360e0b107b2",
        pattern: "(\\.|\\?|;|!|,|\\-)$",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/doc/rustc-dev-guide/ci/sembr/src/main.rs#L23",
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
        index: 9710usize,
        id: "387fc5573d5329b7",
        pattern: "^([A-Za-z]:[/\\\\])",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/common/datasource/src/object_store.rs#L425",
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
        index: 14883usize,
        id: "cf3306a577f53203",
        pattern: "^id = '(C|X|B)' OR id = '(C|X|B)' OR id = '(C|X|B)'$",
        engine: "Rust regex",
        url: "https://github.com/delta-io/delta-rs/blob/365fd2c2f5b825106b41b1c39410165334e5a687/crates/core/src/operations/merge/mod.rs#L4792",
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
        index: 12898usize,
        id: "18d2d7fa0cd9b512",
        pattern: "^use[A-Z0-9]",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/react_rules_of_hooks.rs#L279",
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
        index: 14396usize,
        id: "1e66771988542a29",
        pattern: "^next[/\\\\]dist[/\\\\]compiled[/\\\\]next-server",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L37",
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
        index: 14395usize,
        id: "c14d43a428628f9f",
        pattern: "^next[/\\\\]dist[/\\\\]shared[/\\\\]lib[/\\\\]image-loader",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L34",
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
        index: 1495usize,
        id: "bea8eeeff93afe9d",
        pattern: "(?i)\\bin\\b",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_css_analyze/src/lint/correctness/no_invalid_direction_in_linear_gradient.rs#L62",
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
        index: 14045usize,
        id: "428ccce61e69fbe9",
        pattern: "(?i)\\bpanic\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L31",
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
        index: 14041usize,
        id: "8fab548fc10896b0",
        pattern: "(?i)\\berror\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L27",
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
        index: 14042usize,
        id: "1a9bcf81f08a45ff",
        pattern: "(?i)\\bfailed\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L28",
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
        index: 14704usize,
        id: "c2318c7cf6fb5c52",
        pattern: "(?i)\\blanded\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L351",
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
        index: 14043usize,
        id: "719086dc0c8959a4",
        pattern: "(?i)\\bfailure\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L29",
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
        index: 14707usize,
        id: "8fec609b5db195a9",
        pattern: "(?i)\\bpending\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L354",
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
        index: 14706usize,
        id: "3a9fb53f8e3017e8",
        pattern: "(?i)\\bawaiting\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L353",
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
        index: 14044usize,
        id: "354fd99fc3a0c403",
        pattern: "(?i)\\bexception\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L30",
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
];
mod measurements {
    use super::*;
    fn setup_native_fa57b360e0b107b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA57B360E0B107B2,
        GROUP_NAME,
        "count_rust_pattern_fa57b360e0b107b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa57b360e0b107b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa57b360e0b107b2)]
    fn native_fa57b360e0b107b2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa57b360e0b107b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa57b360e0b107b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA57B360E0B107B2,
        GROUP_NAME,
        "count_rust_pattern_fa57b360e0b107b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa57b360e0b107b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa57b360e0b107b2)]
    fn reference_fa57b360e0b107b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa57b360e0b107b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_387fc5573d5329b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_387FC5573D5329B7,
        GROUP_NAME,
        "count_rust_a_za_z_387fc5573d5329b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_387fc5573d5329b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_387fc5573d5329b7)]
    fn native_387fc5573d5329b7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_387fc5573d5329b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_387fc5573d5329b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_387FC5573D5329B7,
        GROUP_NAME,
        "count_rust_a_za_z_387fc5573d5329b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_387fc5573d5329b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_387fc5573d5329b7)]
    fn reference_387fc5573d5329b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_387fc5573d5329b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf3306a577f53203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF3306A577F53203,
        GROUP_NAME,
        "count_rust_id_c_x_b_cf3306a577f53203"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf3306a577f53203)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf3306a577f53203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf3306a577f53203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf3306a577f53203)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf3306a577f53203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf3306a577f53203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf3306a577f53203)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf3306a577f53203)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf3306a577f53203)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf3306a577f53203)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf3306a577f53203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf3306a577f53203)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf3306a577f53203)]
    fn native_cf3306a577f53203(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf3306a577f53203"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf3306a577f53203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF3306A577F53203,
        GROUP_NAME,
        "count_rust_id_c_x_b_cf3306a577f53203"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf3306a577f53203)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf3306a577f53203)]
    fn reference_cf3306a577f53203(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf3306a577f53203"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d2d7fa0cd9b512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18D2D7FA0CD9B512,
        GROUP_NAME,
        "count_rust_use_a_z0_9_18d2d7fa0cd9b512"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d2d7fa0cd9b512)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d2d7fa0cd9b512)]
    fn native_18d2d7fa0cd9b512(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d2d7fa0cd9b512"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d2d7fa0cd9b512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D2D7FA0CD9B512,
        GROUP_NAME,
        "count_rust_use_a_z0_9_18d2d7fa0cd9b512"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d2d7fa0cd9b512)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d2d7fa0cd9b512)]
    fn reference_18d2d7fa0cd9b512(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d2d7fa0cd9b512"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e66771988542a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E66771988542A29,
        GROUP_NAME,
        "count_rust_next_dist_compiled_next_1e66771988542a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e66771988542a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e66771988542a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e66771988542a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e66771988542a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e66771988542a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e66771988542a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e66771988542a29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e66771988542a29)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e66771988542a29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e66771988542a29)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e66771988542a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e66771988542a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e66771988542a29)]
    fn native_1e66771988542a29(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e66771988542a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e66771988542a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E66771988542A29,
        GROUP_NAME,
        "count_rust_next_dist_compiled_next_1e66771988542a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e66771988542a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e66771988542a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e66771988542a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e66771988542a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e66771988542a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e66771988542a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e66771988542a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e66771988542a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e66771988542a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e66771988542a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e66771988542a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e66771988542a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e66771988542a29)]
    fn reference_1e66771988542a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e66771988542a29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c14d43a428628f9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C14D43A428628F9F,
        GROUP_NAME,
        "count_rust_next_dist_shared_lib_c14d43a428628f9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c14d43a428628f9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c14d43a428628f9f)]
    fn native_c14d43a428628f9f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c14d43a428628f9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c14d43a428628f9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C14D43A428628F9F,
        GROUP_NAME,
        "count_rust_next_dist_shared_lib_c14d43a428628f9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c14d43a428628f9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c14d43a428628f9f)]
    fn reference_c14d43a428628f9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c14d43a428628f9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bea8eeeff93afe9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEA8EEEFF93AFE9D,
        GROUP_NAME,
        "count_rust_i_bin_b_bea8eeeff93afe9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bea8eeeff93afe9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bea8eeeff93afe9d)]
    fn native_bea8eeeff93afe9d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bea8eeeff93afe9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea8eeeff93afe9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA8EEEFF93AFE9D,
        GROUP_NAME,
        "count_rust_i_bin_b_bea8eeeff93afe9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea8eeeff93afe9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea8eeeff93afe9d)]
    fn reference_bea8eeeff93afe9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea8eeeff93afe9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_428ccce61e69fbe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_428CCCE61E69FBE9,
        GROUP_NAME,
        "count_rust_i_bpanic_b_428ccce61e69fbe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_428ccce61e69fbe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_428ccce61e69fbe9)]
    fn native_428ccce61e69fbe9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_428ccce61e69fbe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_428ccce61e69fbe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_428CCCE61E69FBE9,
        GROUP_NAME,
        "count_rust_i_bpanic_b_428ccce61e69fbe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_428ccce61e69fbe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_428ccce61e69fbe9)]
    fn reference_428ccce61e69fbe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_428ccce61e69fbe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fab548fc10896b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FAB548FC10896B0,
        GROUP_NAME,
        "count_rust_i_berror_b_8fab548fc10896b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fab548fc10896b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fab548fc10896b0)]
    fn native_8fab548fc10896b0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fab548fc10896b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fab548fc10896b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FAB548FC10896B0,
        GROUP_NAME,
        "count_rust_i_berror_b_8fab548fc10896b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fab548fc10896b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fab548fc10896b0)]
    fn reference_8fab548fc10896b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fab548fc10896b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a9bcf81f08a45ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A9BCF81F08A45FF,
        GROUP_NAME,
        "count_rust_i_bfailed_b_1a9bcf81f08a45ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a9bcf81f08a45ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a9bcf81f08a45ff)]
    fn native_1a9bcf81f08a45ff(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a9bcf81f08a45ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a9bcf81f08a45ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A9BCF81F08A45FF,
        GROUP_NAME,
        "count_rust_i_bfailed_b_1a9bcf81f08a45ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a9bcf81f08a45ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a9bcf81f08a45ff)]
    fn reference_1a9bcf81f08a45ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a9bcf81f08a45ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2318c7cf6fb5c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2318C7CF6FB5C52,
        GROUP_NAME,
        "count_rust_i_blanded_b_c2318c7cf6fb5c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2318c7cf6fb5c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2318c7cf6fb5c52)]
    fn native_c2318c7cf6fb5c52(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2318c7cf6fb5c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2318c7cf6fb5c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2318C7CF6FB5C52,
        GROUP_NAME,
        "count_rust_i_blanded_b_c2318c7cf6fb5c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2318c7cf6fb5c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2318c7cf6fb5c52)]
    fn reference_c2318c7cf6fb5c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2318c7cf6fb5c52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_719086dc0c8959a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_719086DC0C8959A4,
        GROUP_NAME,
        "count_rust_i_bfailure_b_719086dc0c8959a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_719086dc0c8959a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_719086dc0c8959a4)]
    fn native_719086dc0c8959a4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_719086dc0c8959a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_719086dc0c8959a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_719086DC0C8959A4,
        GROUP_NAME,
        "count_rust_i_bfailure_b_719086dc0c8959a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_719086dc0c8959a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_719086dc0c8959a4)]
    fn reference_719086dc0c8959a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_719086dc0c8959a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fec609b5db195a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FEC609B5DB195A9,
        GROUP_NAME,
        "count_rust_i_bpending_b_8fec609b5db195a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fec609b5db195a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fec609b5db195a9)]
    fn native_8fec609b5db195a9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fec609b5db195a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fec609b5db195a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FEC609B5DB195A9,
        GROUP_NAME,
        "count_rust_i_bpending_b_8fec609b5db195a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fec609b5db195a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fec609b5db195a9)]
    fn reference_8fec609b5db195a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fec609b5db195a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a9fb53f8e3017e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A9FB53F8E3017E8,
        GROUP_NAME,
        "count_rust_i_bawaiting_b_3a9fb53f8e3017e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a9fb53f8e3017e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a9fb53f8e3017e8)]
    fn native_3a9fb53f8e3017e8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a9fb53f8e3017e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9fb53f8e3017e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9FB53F8E3017E8,
        GROUP_NAME,
        "count_rust_i_bawaiting_b_3a9fb53f8e3017e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9fb53f8e3017e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9fb53f8e3017e8)]
    fn reference_3a9fb53f8e3017e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9fb53f8e3017e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_354fd99fc3a0c403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_354FD99FC3A0C403,
        GROUP_NAME,
        "count_rust_i_bexception_b_354fd99fc3a0c403"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::zero_run(args = (7usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::space_run(args = (8usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::newline_run(args = (9usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::alternating(args = (10usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_354fd99fc3a0c403)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_354fd99fc3a0c403)]
    fn native_354fd99fc3a0c403(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_354fd99fc3a0c403"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_354fd99fc3a0c403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_354FD99FC3A0C403,
        GROUP_NAME,
        "count_rust_i_bexception_b_354fd99fc3a0c403"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_354fd99fc3a0c403)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_354fd99fc3a0c403)]
    fn reference_354fd99fc3a0c403(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_354fd99fc3a0c403"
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
                criterion::BenchmarkId::new(NATIVE_FA57B360E0B107B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa57b360e0b107b2(regime);
                    bencher.iter(|| native_fa57b360e0b107b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA57B360E0B107B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa57b360e0b107b2(regime);
                    bencher.iter(|| reference_fa57b360e0b107b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_387FC5573D5329B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_387fc5573d5329b7(regime);
                    bencher.iter(|| native_387fc5573d5329b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_387FC5573D5329B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_387fc5573d5329b7(regime);
                    bencher.iter(|| reference_387fc5573d5329b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF3306A577F53203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf3306a577f53203(regime);
                    bencher.iter(|| native_cf3306a577f53203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF3306A577F53203.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf3306a577f53203(regime);
                    bencher.iter(|| reference_cf3306a577f53203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D2D7FA0CD9B512.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d2d7fa0cd9b512(regime);
                    bencher.iter(|| native_18d2d7fa0cd9b512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D2D7FA0CD9B512.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d2d7fa0cd9b512(regime);
                    bencher.iter(|| reference_18d2d7fa0cd9b512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E66771988542A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e66771988542a29(regime);
                    bencher.iter(|| native_1e66771988542a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E66771988542A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e66771988542a29(regime);
                    bencher.iter(|| reference_1e66771988542a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C14D43A428628F9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c14d43a428628f9f(regime);
                    bencher.iter(|| native_c14d43a428628f9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C14D43A428628F9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c14d43a428628f9f(regime);
                    bencher.iter(|| reference_c14d43a428628f9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEA8EEEFF93AFE9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bea8eeeff93afe9d(regime);
                    bencher.iter(|| native_bea8eeeff93afe9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA8EEEFF93AFE9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea8eeeff93afe9d(regime);
                    bencher.iter(|| reference_bea8eeeff93afe9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_428CCCE61E69FBE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_428ccce61e69fbe9(regime);
                    bencher.iter(|| native_428ccce61e69fbe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_428CCCE61E69FBE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_428ccce61e69fbe9(regime);
                    bencher.iter(|| reference_428ccce61e69fbe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FAB548FC10896B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fab548fc10896b0(regime);
                    bencher.iter(|| native_8fab548fc10896b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FAB548FC10896B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fab548fc10896b0(regime);
                    bencher.iter(|| reference_8fab548fc10896b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A9BCF81F08A45FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a9bcf81f08a45ff(regime);
                    bencher.iter(|| native_1a9bcf81f08a45ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A9BCF81F08A45FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a9bcf81f08a45ff(regime);
                    bencher.iter(|| reference_1a9bcf81f08a45ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2318C7CF6FB5C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2318c7cf6fb5c52(regime);
                    bencher.iter(|| native_c2318c7cf6fb5c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2318C7CF6FB5C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2318c7cf6fb5c52(regime);
                    bencher.iter(|| reference_c2318c7cf6fb5c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_719086DC0C8959A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_719086dc0c8959a4(regime);
                    bencher.iter(|| native_719086dc0c8959a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_719086DC0C8959A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_719086dc0c8959a4(regime);
                    bencher.iter(|| reference_719086dc0c8959a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FEC609B5DB195A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fec609b5db195a9(regime);
                    bencher.iter(|| native_8fec609b5db195a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FEC609B5DB195A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fec609b5db195a9(regime);
                    bencher.iter(|| reference_8fec609b5db195a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A9FB53F8E3017E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a9fb53f8e3017e8(regime);
                    bencher.iter(|| native_3a9fb53f8e3017e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9FB53F8E3017E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9fb53f8e3017e8(regime);
                    bencher.iter(|| reference_3a9fb53f8e3017e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_354FD99FC3A0C403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_354fd99fc3a0c403(regime);
                    bencher.iter(|| native_354fd99fc3a0c403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_354FD99FC3A0C403.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_354fd99fc3a0c403(regime);
                    bencher.iter(|| reference_354fd99fc3a0c403(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FA57B360E0B107B2 , REFERENCE_FA57B360E0B107B2 , NATIVE_387FC5573D5329B7 , REFERENCE_387FC5573D5329B7 , NATIVE_CF3306A577F53203 , REFERENCE_CF3306A577F53203 , NATIVE_18D2D7FA0CD9B512 , REFERENCE_18D2D7FA0CD9B512 , NATIVE_1E66771988542A29 , REFERENCE_1E66771988542A29 , NATIVE_C14D43A428628F9F , REFERENCE_C14D43A428628F9F , NATIVE_BEA8EEEFF93AFE9D , REFERENCE_BEA8EEEFF93AFE9D , NATIVE_428CCCE61E69FBE9 , REFERENCE_428CCCE61E69FBE9 , NATIVE_8FAB548FC10896B0 , REFERENCE_8FAB548FC10896B0 , NATIVE_1A9BCF81F08A45FF , REFERENCE_1A9BCF81F08A45FF , NATIVE_C2318C7CF6FB5C52 , REFERENCE_C2318C7CF6FB5C52 , NATIVE_719086DC0C8959A4 , REFERENCE_719086DC0C8959A4 , NATIVE_8FEC609B5DB195A9 , REFERENCE_8FEC609B5DB195A9 , NATIVE_3A9FB53F8E3017E8 , REFERENCE_3A9FB53F8E3017E8 , NATIVE_354FD99FC3A0C403 , REFERENCE_354FD99FC3A0C403] , } , } ,);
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
